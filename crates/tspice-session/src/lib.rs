//! tspice-session: the single API used by the CLI, the MCP server and the app.
//!
//! - **Documents** (schematics, netlists, results) are opened by path and get
//!   a [`DocId`]. One document is *active*; tools that take an optional path
//!   default to it.
//! - **Operations** ([`ops::Operation`]) are typed, serializable edits with
//!   undo/redo. Each one is recorded in the operation log and emits an
//!   [`Event::DocumentChanged`].
//! - **Runs** go through [`pipeline::run`]: schematic → netlist →
//!   parse/elaborate → simulate → `.raw`/`.op.raw`/`.log`/`.db`/`.tsw` next to
//!   the input. They run synchronously ([`Session::run`]) or as background
//!   jobs with progress events and cancellation ([`Session::start_run`]).
//! - **Queries** ([`results::Results`]): signals, decimated reads, statistics,
//!   operating point, ad-hoc `.meas`, CSV/SQLite export, PNG plots.

pub mod config;
pub mod diag;
pub mod kicad;
pub mod measure;
pub mod ops;
pub mod pipeline;
pub mod plot;
pub mod prep;
pub mod results;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tspice_schematic::Schematic;
use tspice_schematic::asc::AscItem;
use tspice_schematic::connectivity::{Connectivity, NetKind};

pub use config::SessionConfig;
pub use diag::{Diagnostic, Severity};
pub use ops::{OpEffect, OpError, Operation, Pt, Target};
pub use pipeline::{FileKind, RunControl, RunOptions, RunOutput, RunStatus, RunSummary};
pub use results::Results;
pub use tspice_netlist::kicad::Dialect;
pub use tspice_schematic::library::SymbolLibrary;

pub type DocId = u64;
pub type JobId = u64;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("format error: {0}")]
    Format(String),
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Op(#[from] OpError),
    #[error("no active design")]
    NoActive,
}

/// Document content.
#[derive(Debug, Clone)]
pub enum Content {
    Schematic(Schematic),
    Netlist(String),
    Results,
}

/// An open document.
#[derive(Debug)]
pub struct Document {
    pub id: DocId,
    pub path: PathBuf,
    pub kind: FileKind,
    pub content: Content,
    pub dirty: bool,
    undo: Vec<(Content, String)>,
    redo: Vec<(Content, String)>,
    /// Latest results (from a run, or loaded from disk).
    pub results: Option<Arc<Results>>,
    pub last_run: Option<RunSummary>,
    pub last_log: Option<String>,
}

impl Document {
    /// Current text of a schematic or netlist.
    pub fn text(&self) -> Option<String> {
        match &self.content {
            Content::Schematic(s) => Some(s.to_text()),
            Content::Netlist(t) => Some(t.clone()),
            Content::Results => None,
        }
    }
}

/// Serializable document summary.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DocInfo {
    pub id: DocId,
    pub path: PathBuf,
    pub kind: FileKind,
    pub dirty: bool,
    pub active: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    pub has_results: bool,
}

/// Something that happened in the session (pushed to subscribers).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    DocumentOpened {
        doc: DocId,
        path: PathBuf,
        kind: FileKind,
    },
    DocumentClosed {
        doc: DocId,
    },
    DocumentChanged {
        doc: DocId,
        seq: u64,
        description: String,
        effect: Option<OpEffect>,
    },
    DocumentSaved {
        doc: DocId,
        path: PathBuf,
    },
    JobStarted {
        job: JobId,
        doc: DocId,
    },
    JobProgress {
        job: JobId,
        fraction: f64,
        x: f64,
    },
    JobFinished {
        job: JobId,
        doc: DocId,
        status: RunStatus,
    },
}

/// One entry of the operation log (agent audit trail).
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OpLogEntry {
    pub seq: u64,
    pub doc: DocId,
    /// The operation, or `None` for undo/redo.
    pub op: Option<Operation>,
    pub description: String,
    /// Seconds since the Unix epoch.
    pub time: f64,
}

/// Job state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    Running,
    Finished,
}

/// Serializable job status.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct JobInfo {
    pub id: JobId,
    pub doc: DocId,
    pub path: PathBuf,
    pub state: JobState,
    pub progress: f64,
    /// Current value of the independent variable (time, frequency, ...).
    pub x: f64,
    pub elapsed_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<RunSummary>,
    /// 1-based `.step` point being simulated.
    #[serde(default)]
    pub step: usize,
    /// Number of `.step` points (1 when not stepped; 0 before the run starts).
    #[serde(default)]
    pub steps: usize,
    /// End of the analysis axis (`tstop`, ...), when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_end: Option<f64>,
    /// The job is paused (see [`Session::pause`]).
    #[serde(default)]
    pub paused: bool,
}

struct JobShared {
    progress: f64,
    x: f64,
    step: usize,
    steps: usize,
    x_end: Option<f64>,
    output: Option<RunOutput>,
    finished_at: Option<f64>,
}

struct Job {
    id: JobId,
    doc: DocId,
    path: PathBuf,
    started: Instant,
    shared: Arc<Mutex<JobShared>>,
    cancel: Arc<AtomicBool>,
    pause: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
    collected: bool,
    summary: Option<RunSummary>,
}

type Subscribers = Arc<Mutex<Vec<mpsc::Sender<Event>>>>;

fn emit(subs: &Subscribers, e: Event) {
    let mut v = subs.lock().unwrap();
    v.retain(|s| s.send(e.clone()).is_ok());
}

fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// A pin on a net.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PinInfo {
    /// Instance (or element) name.
    pub instance: String,
    /// Pin name (symbol pin name, or a role such as `+`, `d`, `b`).
    pub pin: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Pt>,
}

/// One electrical net.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct NetInfo {
    pub name: String,
    /// `ground`, `label`, `auto`, `pin-only`, `unconnected`, `floating`, or `node` (netlists).
    pub kind: String,
    pub pins: Vec<PinInfo>,
}

/// A schematic item, for listing and targeting.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ItemInfo {
    pub index: usize,
    /// `symbol`, `wire`, `flag`, `text`, ...
    pub kind: String,
    pub summary: String,
}

/// Symbol library entry with details.
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SymbolInfo {
    pub name: String,
    pub path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub attributes: Vec<(String, String)>,
    /// Pins in SPICE order: (name, x, y) in symbol coordinates.
    pub pins: Vec<(String, i32, i32)>,
}

/// The session: open documents, the operation log, jobs and subscribers.
pub struct Session {
    pub config: SessionConfig,
    library: Arc<SymbolLibrary>,
    docs: BTreeMap<DocId, Document>,
    active: Option<DocId>,
    next_doc: DocId,
    jobs: BTreeMap<JobId, Job>,
    next_job: JobId,
    oplog: Vec<OpLogEntry>,
    subscribers: Subscribers,
}

impl Default for Session {
    fn default() -> Self {
        Session::new(SessionConfig::discover())
    }
}

fn canon(p: &Path) -> PathBuf {
    std::fs::canonicalize(p)
        .or_else(|_| std::path::absolute(p))
        .unwrap_or_else(|_| p.to_path_buf())
}

impl Session {
    pub fn new(config: SessionConfig) -> Session {
        let library = Arc::new(config.symbol_library());
        Session {
            config,
            library,
            docs: BTreeMap::new(),
            active: None,
            next_doc: 1,
            jobs: BTreeMap::new(),
            next_job: 1,
            oplog: Vec::new(),
            subscribers: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn library(&self) -> &SymbolLibrary {
        &self.library
    }

    /// Receive every future [`Event`].
    pub fn subscribe(&self) -> mpsc::Receiver<Event> {
        let (tx, rx) = mpsc::channel();
        self.subscribers.lock().unwrap().push(tx);
        rx
    }

    fn emit(&self, e: Event) {
        emit(&self.subscribers, e);
    }

    // ------------------------------------------------------------ documents

    /// Open a document (or return the already-open one). Returns its id and
    /// whether it was already open. The document becomes active.
    pub fn open(&mut self, path: impl AsRef<Path>) -> Result<(DocId, bool), SessionError> {
        let path = canon(path.as_ref());
        if let Some(id) = self.find(&path) {
            self.active = Some(id);
            return Ok((id, true));
        }
        if !path.exists() {
            return Err(SessionError::NotFound(path.display().to_string()));
        }
        let kind = FileKind::of(&path).ok_or_else(|| {
            SessionError::Invalid(format!(
                "unsupported file type: {} (expected .asc, .cir/.net/.sp/.lib/.sub, or .raw)",
                path.display()
            ))
        })?;
        let (content, results) = match kind {
            FileKind::Schematic => (Content::Schematic(Schematic::read(&path)?), None),
            FileKind::Netlist => (Content::Netlist(pipeline::read_netlist_text(&path)?), None),
            FileKind::Results => (Content::Results, Some(Arc::new(Results::open(&path)?))),
            FileKind::Symbol => {
                return Err(SessionError::Invalid(
                    "symbols (.asy) cannot be opened as documents yet".into(),
                ));
            }
        };
        Ok((self.insert_doc(path, kind, content, results), false))
    }

    /// Create a new, unsaved document at `path` with the given text.
    pub fn create(&mut self, path: impl AsRef<Path>, text: &str) -> Result<DocId, SessionError> {
        let path = std::path::absolute(path.as_ref()).unwrap_or_else(|_| path.as_ref().into());
        if self.find(&path).is_some() {
            return Err(SessionError::Invalid(format!(
                "{} is already open",
                path.display()
            )));
        }
        let kind = FileKind::of(&path)
            .filter(|k| matches!(k, FileKind::Schematic | FileKind::Netlist))
            .ok_or_else(|| SessionError::Invalid("expected an .asc or netlist path".into()))?;
        let content = match kind {
            FileKind::Schematic => Content::Schematic(if text.trim().is_empty() {
                Schematic::default()
            } else {
                Schematic::parse_str(text)
            }),
            _ => Content::Netlist(text.to_string()),
        };
        let id = self.insert_doc(path, kind, content, None);
        self.docs.get_mut(&id).unwrap().dirty = true;
        Ok(id)
    }

    fn insert_doc(
        &mut self,
        path: PathBuf,
        kind: FileKind,
        content: Content,
        results: Option<Arc<Results>>,
    ) -> DocId {
        let id = self.next_doc;
        self.next_doc += 1;
        self.docs.insert(
            id,
            Document {
                id,
                path: path.clone(),
                kind,
                content,
                dirty: false,
                undo: Vec::new(),
                redo: Vec::new(),
                results,
                last_run: None,
                last_log: None,
            },
        );
        self.active = Some(id);
        self.emit(Event::DocumentOpened {
            doc: id,
            path,
            kind,
        });
        id
    }

    pub fn close(&mut self, id: DocId) -> Result<(), SessionError> {
        self.docs
            .remove(&id)
            .ok_or_else(|| SessionError::NotFound(format!("document {id}")))?;
        if self.active == Some(id) {
            self.active = self.docs.keys().next_back().copied();
        }
        self.emit(Event::DocumentClosed { doc: id });
        Ok(())
    }

    pub fn find(&self, path: &Path) -> Option<DocId> {
        let p = canon(path);
        self.docs
            .values()
            .find(|d| d.path == p || d.path == path)
            .map(|d| d.id)
    }

    pub fn active(&self) -> Option<DocId> {
        self.active
    }

    pub fn set_active(&mut self, id: DocId) -> Result<(), SessionError> {
        self.doc(id)?;
        self.active = Some(id);
        Ok(())
    }

    /// The document for an optional path: the open one, opened on demand,
    /// or the active document when `path` is `None`.
    pub fn resolve(&mut self, path: Option<&str>) -> Result<DocId, SessionError> {
        match path.map(str::trim).filter(|p| !p.is_empty()) {
            None => self.active.ok_or(SessionError::NoActive),
            Some(p) => {
                if let Some(rest) = p.strip_prefix('#')
                    && let Ok(id) = rest.parse::<DocId>()
                    && self.docs.contains_key(&id)
                {
                    return Ok(id);
                }
                let path = Path::new(p);
                match self.find(path) {
                    Some(id) => Ok(id),
                    None => Ok(self.open(path)?.0),
                }
            }
        }
    }

    pub fn doc(&self, id: DocId) -> Result<&Document, SessionError> {
        self.docs
            .get(&id)
            .ok_or_else(|| SessionError::NotFound(format!("document {id}")))
    }

    fn doc_mut(&mut self, id: DocId) -> Result<&mut Document, SessionError> {
        self.docs
            .get_mut(&id)
            .ok_or_else(|| SessionError::NotFound(format!("document {id}")))
    }

    pub fn info(&self, id: DocId) -> Result<DocInfo, SessionError> {
        let d = self.doc(id)?;
        Ok(DocInfo {
            id,
            path: d.path.clone(),
            kind: d.kind,
            dirty: d.dirty,
            active: self.active == Some(id),
            can_undo: !d.undo.is_empty(),
            can_redo: !d.redo.is_empty(),
            has_results: d.results.is_some(),
        })
    }

    pub fn documents(&self) -> Vec<DocInfo> {
        self.docs
            .keys()
            .filter_map(|&id| self.info(id).ok())
            .collect()
    }

    /// Text of a schematic or netlist document.
    pub fn text(&self, id: DocId) -> Result<String, SessionError> {
        self.doc(id)?
            .text()
            .ok_or_else(|| SessionError::Invalid("results documents have no text".into()))
    }

    /// Save a document (optionally under a new path).
    pub fn save(&mut self, id: DocId, path: Option<&Path>) -> Result<PathBuf, SessionError> {
        let d = self.doc_mut(id)?;
        let target = path
            .map(Path::to_path_buf)
            .unwrap_or_else(|| d.path.clone());
        match &d.content {
            Content::Schematic(s) => s.write(&target)?,
            Content::Netlist(t) => std::fs::write(&target, t)?,
            Content::Results => {
                return Err(SessionError::Invalid(
                    "results documents cannot be saved".into(),
                ));
            }
        }
        d.path = canon(&target);
        d.dirty = false;
        let p = d.path.clone();
        self.emit(Event::DocumentSaved {
            doc: id,
            path: p.clone(),
        });
        Ok(p)
    }

    // ------------------------------------------------------------ operations

    /// Apply an operation. It is recorded for undo and in the operation log.
    pub fn apply(&mut self, id: DocId, op: &Operation) -> Result<OpEffect, SessionError> {
        let library = self.library.clone();
        let d = self.doc_mut(id)?;
        let dir = d.path.parent().map(Path::to_path_buf);
        let before = d.content.clone();
        let effect = match &mut d.content {
            Content::Schematic(s) => ops::apply_schematic(s, op, &library, dir.as_deref())?,
            Content::Netlist(t) => {
                let (nt, e) = ops::apply_text(t, op)?;
                *t = nt;
                e
            }
            Content::Results => {
                return Err(SessionError::Invalid(
                    "results documents cannot be edited".into(),
                ));
            }
        };
        d.undo.push((before, effect.description.clone()));
        d.redo.clear();
        d.dirty = true;
        self.log_op(
            id,
            Some(op.clone()),
            effect.description.clone(),
            Some(effect.clone()),
        );
        Ok(effect)
    }

    /// Apply several operations; stops at the first error (earlier ones stay
    /// applied and are individually undoable).
    pub fn apply_all(
        &mut self,
        id: DocId,
        ops: &[Operation],
    ) -> Result<Vec<OpEffect>, SessionError> {
        ops.iter().map(|op| self.apply(id, op)).collect()
    }

    /// Replace the content to mirror an editor that owns the document (the
    /// app): not an edit, so no undo entry, no log entry and no event.
    /// `dirty` is set to the editor's state.
    pub fn sync_text(&mut self, id: DocId, text: &str, dirty: bool) -> Result<(), SessionError> {
        let d = self.doc_mut(id)?;
        match &mut d.content {
            Content::Schematic(s) => {
                if s.to_text() != text {
                    *s = Schematic::parse_str(text);
                }
            }
            Content::Netlist(t) => {
                if t != text {
                    *t = text.to_string();
                }
            }
            Content::Results => {
                return Err(SessionError::Invalid(
                    "results documents have no text".into(),
                ));
            }
        }
        d.dirty = dirty;
        Ok(())
    }

    /// Drop cached results (and the last run's log) so the next read loads
    /// them again from disk, e.g. after another process re-simulated.
    pub fn forget_results(&mut self, id: DocId) -> Result<(), SessionError> {
        let d = self.doc_mut(id)?;
        d.results = None;
        d.last_log = None;
        Ok(())
    }

    /// Replace the whole content (undoable).
    pub fn set_text(&mut self, id: DocId, text: &str) -> Result<OpEffect, SessionError> {
        self.apply(
            id,
            &Operation::SetText {
                text: text.to_string(),
            },
        )
    }

    fn log_op(
        &mut self,
        doc: DocId,
        op: Option<Operation>,
        description: String,
        effect: Option<OpEffect>,
    ) {
        let seq = self.oplog.len() as u64 + 1;
        self.oplog.push(OpLogEntry {
            seq,
            doc,
            op,
            description: description.clone(),
            time: now(),
        });
        self.emit(Event::DocumentChanged {
            doc,
            seq,
            description,
            effect,
        });
    }

    pub fn undo(&mut self, id: DocId) -> Result<String, SessionError> {
        let d = self.doc_mut(id)?;
        let (prev, desc) = d
            .undo
            .pop()
            .ok_or_else(|| SessionError::Invalid("nothing to undo".into()))?;
        let cur = std::mem::replace(&mut d.content, prev);
        d.redo.push((cur, desc.clone()));
        d.dirty = true;
        let msg = format!("undo {desc}");
        self.log_op(id, None, msg.clone(), None);
        Ok(msg)
    }

    pub fn redo(&mut self, id: DocId) -> Result<String, SessionError> {
        let d = self.doc_mut(id)?;
        let (next, desc) = d
            .redo
            .pop()
            .ok_or_else(|| SessionError::Invalid("nothing to redo".into()))?;
        let cur = std::mem::replace(&mut d.content, next);
        d.undo.push((cur, desc.clone()));
        d.dirty = true;
        let msg = format!("redo {desc}");
        self.log_op(id, None, msg.clone(), None);
        Ok(msg)
    }

    pub fn op_log(&self) -> &[OpLogEntry] {
        &self.oplog
    }

    // ------------------------------------------------------------ queries

    /// The netlist of a document (generated for schematics) plus diagnostics.
    pub fn netlist(&self, id: DocId) -> Result<(String, Vec<Diagnostic>), SessionError> {
        let d = self.doc(id)?;
        match &d.content {
            Content::Schematic(s) => {
                Ok(pipeline::netlist_from_schematic(s, &d.path, &self.library))
            }
            Content::Netlist(t) => Ok((t.clone(), Vec::new())),
            Content::Results => Err(SessionError::Invalid(
                "results documents have no netlist".into(),
            )),
        }
    }

    /// Parse + elaborate the document; return all diagnostics.
    pub fn check(&self, id: DocId) -> Result<Vec<Diagnostic>, SessionError> {
        let d = self.doc(id)?;
        let text = self.text(id)?;
        Ok(pipeline::check(
            &d.path,
            Some(&text),
            &self.config,
            &self.library,
        )?)
    }

    /// Items of a schematic, with indices usable as [`Target::Item`].
    pub fn items(&self, id: DocId) -> Result<Vec<ItemInfo>, SessionError> {
        let d = self.doc(id)?;
        let Content::Schematic(s) = &d.content else {
            return Err(SessionError::Invalid("not a schematic".into()));
        };
        Ok(s.items
            .iter()
            .enumerate()
            .map(|(index, it)| {
                let (kind, summary) = match it {
                    AscItem::Wire(w) => (
                        "wire",
                        format!("({}, {})-({}, {})", w.a.x, w.a.y, w.b.x, w.b.y),
                    ),
                    AscItem::Flag(f) => {
                        ("flag", format!("{} at ({}, {})", f.name, f.pos.x, f.pos.y))
                    }
                    AscItem::DataFlag(f) => ("dataflag", f.expr.clone()),
                    AscItem::BusTap(_) => ("bustap", String::new()),
                    AscItem::Symbol(sy) => {
                        let attrs: Vec<String> = sy
                            .attrs
                            .iter()
                            .filter(|a| !a.key.eq_ignore_ascii_case("InstName"))
                            .map(|a| format!("{}={}", a.key, a.value))
                            .collect();
                        (
                            "symbol",
                            format!(
                                "{} {} at ({}, {}) {} {}",
                                sy.inst_name(),
                                sy.name,
                                sy.pos.x,
                                sy.pos.y,
                                sy.orientation.as_str(),
                                attrs.join(" ")
                            )
                            .trim_end()
                            .to_string(),
                        )
                    }
                    AscItem::Text(t) => ("text", t.text.clone()),
                    AscItem::Shape(_) => ("shape", String::new()),
                    AscItem::Unknown(u) => ("unknown", u.line.clone()),
                };
                ItemInfo {
                    index,
                    kind: kind.into(),
                    summary,
                }
            })
            .collect())
    }

    /// Nets with their connected pins.
    pub fn connectivity(&self, id: DocId) -> Result<Vec<NetInfo>, SessionError> {
        let d = self.doc(id)?;
        match &d.content {
            Content::Schematic(s) => Ok(schematic_nets(s, &d.path, &self.library)),
            Content::Netlist(t) => netlist_nets(t, &d.path, &self.config),
            Content::Results => Err(SessionError::Invalid(
                "results documents have no circuit".into(),
            )),
        }
    }

    /// Search the symbol library.
    pub fn search_symbols(
        &self,
        query: &str,
        limit: usize,
    ) -> Vec<tspice_schematic::library::SymbolEntry> {
        self.library.search(query, limit)
    }

    /// Details of a library symbol.
    pub fn symbol_info(&self, name: &str) -> Result<SymbolInfo, SessionError> {
        let r = self
            .library
            .resolve(name, None)
            .ok_or_else(|| SessionError::NotFound(format!("symbol {name}")))?;
        let sym = &r.symbol;
        Ok(SymbolInfo {
            name: r.rel_path.trim_end_matches(".asy").replace('/', "\\"),
            path: r.path.clone(),
            prefix: sym.attr("Prefix").map(str::to_string),
            description: sym.attr("Description").map(str::to_string),
            attributes: sym
                .items
                .iter()
                .filter_map(|i| match i {
                    tspice_schematic::asy::AsyItem::Attr(a) => {
                        Some((a.key.clone(), a.value.clone()))
                    }
                    _ => None,
                })
                .collect(),
            pins: sym
                .pins_in_order()
                .iter()
                .map(|p| (p.name().to_string(), p.pos.x, p.pos.y))
                .collect(),
        })
    }

    // ------------------------------------------------------------ results

    /// Results for a document: from the last run, or loaded from `<name>.raw`.
    pub fn results(&mut self, id: DocId) -> Result<Arc<Results>, SessionError> {
        self.poll_jobs();
        let d = self.doc_mut(id)?;
        if let Some(r) = &d.results {
            return Ok(r.clone());
        }
        let r = Arc::new(Results::open(&d.path)?);
        d.results = Some(r.clone());
        Ok(r)
    }

    /// Log text of the last run (or `<name>.log` on disk).
    pub fn log(&mut self, id: DocId) -> Result<String, SessionError> {
        self.poll_jobs();
        let d = self.doc(id)?;
        if let Some(l) = &d.last_log {
            return Ok(l.clone());
        }
        let p = pipeline::output_base(&d.path, None);
        let mut s = p.into_os_string();
        s.push(".log");
        let bytes = std::fs::read(PathBuf::from(&s)).map_err(|_| {
            SessionError::NotFound(format!(
                "{} (run the simulation first)",
                PathBuf::from(&s).display()
            ))
        })?;
        Ok(tspice_netlist::decode(&bytes).0)
    }

    // ------------------------------------------------------------ runs

    fn run_input(&self, id: DocId) -> Result<(PathBuf, String), SessionError> {
        let d = self.doc(id)?;
        if d.kind == FileKind::Results {
            return Err(SessionError::Invalid(
                "cannot simulate a results file".into(),
            ));
        }
        Ok((d.path.clone(), self.text(id)?))
    }

    fn install(&mut self, id: DocId, out: RunOutput) -> RunSummary {
        let summary = out.summary.clone();
        if let Some(d) = self.docs.get_mut(&id) {
            d.last_log = Some(out.log.clone());
            d.last_run = Some(summary.clone());
            if let Some(main) = out.main {
                let double = summary.precision == "double";
                d.results = Some(Arc::new(Results::from_run(
                    summary.files.raw.clone(),
                    main,
                    out.op,
                    Some(out.log),
                    double,
                )));
            } else {
                d.results = None;
            }
        }
        summary
    }

    /// Run a document synchronously.
    pub fn run(&mut self, id: DocId, opts: &RunOptions) -> Result<RunSummary, SessionError> {
        self.run_with(id, opts, &RunControl::default())
    }

    /// Run synchronously with a progress callback / cancel flag.
    pub fn run_with(
        &mut self,
        id: DocId,
        opts: &RunOptions,
        ctl: &RunControl,
    ) -> Result<RunSummary, SessionError> {
        let (path, text) = self.run_input(id)?;
        let out = pipeline::run(&path, Some(&text), &self.config, &self.library, opts, ctl);
        Ok(self.install(id, out))
    }

    /// Start a run in a background thread. Progress and completion are
    /// reported as events; poll with [`Session::job`].
    pub fn start_run(&mut self, id: DocId, opts: &RunOptions) -> Result<JobId, SessionError> {
        self.poll_jobs();
        if let Some(j) = self.jobs.values().find(|j| j.doc == id && !j.collected) {
            return Err(SessionError::Invalid(format!(
                "document {id} is already simulating (job {})",
                j.id
            )));
        }
        let (path, text) = self.run_input(id)?;
        let job = self.next_job;
        self.next_job += 1;
        let shared = Arc::new(Mutex::new(JobShared {
            progress: 0.0,
            x: 0.0,
            step: 0,
            steps: 0,
            x_end: None,
            output: None,
            finished_at: None,
        }));
        let cancel = Arc::new(AtomicBool::new(false));
        let subs = self.subscribers.clone();
        let progress: tspice_sim::ProgressFn = {
            let shared = shared.clone();
            let subs = subs.clone();
            let last = Arc::new(Mutex::new((Instant::now(), -1.0f64)));
            Arc::new(move |p: tspice_sim::Progress| {
                {
                    let mut s = shared.lock().unwrap();
                    s.progress = p.fraction;
                    s.x = p.x;
                }
                let mut l = last.lock().unwrap();
                if l.0.elapsed().as_millis() >= 100 || p.fraction - l.1 >= 0.05 {
                    *l = (Instant::now(), p.fraction);
                    emit(
                        &subs,
                        Event::JobProgress {
                            job,
                            fraction: p.fraction,
                            x: p.x,
                        },
                    );
                }
            })
        };
        let pause = Arc::new(AtomicBool::new(false));
        let detail: pipeline::ProgressDetailFn = {
            let shared = shared.clone();
            Arc::new(move |d: pipeline::ProgressDetail| {
                let mut s = shared.lock().unwrap();
                s.step = d.step;
                s.steps = d.steps;
                s.x_end = d.x_end;
            })
        };
        let ctl = RunControl {
            progress: Some(progress),
            cancel: Some(cancel.clone()),
            pause: Some(pause.clone()),
            detail: Some(detail),
        };
        let config = self.config.clone();
        let library = self.library.clone();
        let opts = opts.clone();
        let sh = shared.clone();
        let p2 = path.clone();
        let handle = std::thread::Builder::new()
            .name(format!("tspice-job-{job}"))
            .spawn(move || {
                let out = pipeline::run(&p2, Some(&text), &config, &library, &opts, &ctl);
                let status = out.summary.status;
                {
                    let mut s = sh.lock().unwrap();
                    s.output = Some(out);
                    s.progress = 1.0;
                    s.finished_at = Some(now());
                }
                emit(
                    &subs,
                    Event::JobFinished {
                        job,
                        doc: id,
                        status,
                    },
                );
            })?;
        self.jobs.insert(
            job,
            Job {
                id: job,
                doc: id,
                path,
                started: Instant::now(),
                shared,
                cancel,
                pause,
                handle: Some(handle),
                collected: false,
                summary: None,
            },
        );
        self.emit(Event::JobStarted { job, doc: id });
        Ok(job)
    }

    /// Move finished job outputs into their documents.
    pub fn poll_jobs(&mut self) {
        let done: Vec<JobId> = self
            .jobs
            .values()
            .filter(|j| !j.collected && j.shared.lock().unwrap().output.is_some())
            .map(|j| j.id)
            .collect();
        for id in done {
            let (doc, out, handle) = {
                let j = self.jobs.get_mut(&id).unwrap();
                j.collected = true;
                let out = j.shared.lock().unwrap().output.take();
                (j.doc, out, j.handle.take())
            };
            if let Some(h) = handle {
                let _ = h.join();
            }
            if let Some(out) = out {
                let s = self.install(doc, out);
                self.jobs.get_mut(&id).unwrap().summary = Some(s);
            }
        }
    }

    pub fn job(&mut self, id: JobId) -> Result<JobInfo, SessionError> {
        self.poll_jobs();
        let j = self
            .jobs
            .get(&id)
            .ok_or_else(|| SessionError::NotFound(format!("job {id}")))?;
        let s = j.shared.lock().unwrap();
        Ok(JobInfo {
            id,
            doc: j.doc,
            path: j.path.clone(),
            state: if j.collected {
                JobState::Finished
            } else {
                JobState::Running
            },
            progress: s.progress,
            x: s.x,
            elapsed_s: j.started.elapsed().as_secs_f64(),
            summary: j.summary.clone(),
            step: s.step,
            steps: s.steps,
            x_end: s.x_end,
            paused: !j.collected && j.pause.load(Ordering::Relaxed),
        })
    }

    pub fn jobs(&mut self) -> Vec<JobInfo> {
        let ids: Vec<JobId> = self.jobs.keys().copied().collect();
        ids.into_iter().filter_map(|id| self.job(id).ok()).collect()
    }

    /// The most recent job of a document.
    pub fn latest_job(&self, doc: DocId) -> Option<JobId> {
        self.jobs
            .values()
            .filter(|j| j.doc == doc)
            .map(|j| j.id)
            .max()
    }

    pub fn is_running(&mut self, doc: Option<DocId>) -> bool {
        self.poll_jobs();
        self.jobs
            .values()
            .any(|j| !j.collected && doc.is_none_or(|d| d == j.doc))
    }

    /// Pause (or resume) a running job. A paused job holds its solver state
    /// at the last accepted point; resuming continues the same run, so the
    /// results equal an uninterrupted run's.
    pub fn pause(&mut self, id: JobId, paused: bool) -> Result<(), SessionError> {
        let j = self
            .jobs
            .get(&id)
            .ok_or_else(|| SessionError::NotFound(format!("job {id}")))?;
        j.pause.store(paused, Ordering::Relaxed);
        Ok(())
    }

    pub fn cancel(&mut self, id: JobId) -> Result<(), SessionError> {
        let j = self
            .jobs
            .get(&id)
            .ok_or_else(|| SessionError::NotFound(format!("job {id}")))?;
        j.cancel.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// Block until a job finishes (or `timeout` passes); returns its status.
    pub fn wait(
        &mut self,
        id: JobId,
        timeout: Option<std::time::Duration>,
    ) -> Result<JobInfo, SessionError> {
        self.wait_with(id, timeout, |_| {})
    }

    /// Like [`Session::wait`], calling `on_progress` periodically while waiting.
    pub fn wait_with(
        &mut self,
        id: JobId,
        timeout: Option<std::time::Duration>,
        mut on_progress: impl FnMut(&JobInfo),
    ) -> Result<JobInfo, SessionError> {
        let t0 = Instant::now();
        loop {
            let info = self.job(id)?;
            if info.state == JobState::Finished || timeout.is_some_and(|t| t0.elapsed() >= t) {
                return Ok(info);
            }
            on_progress(&info);
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }
}

/// Nets of a schematic with the pins on them.
pub fn schematic_nets(sch: &Schematic, path: &Path, library: &SymbolLibrary) -> Vec<NetInfo> {
    let dir = path.parent();
    let syms: Vec<Option<Arc<tspice_schematic::Symbol>>> = sch
        .items
        .iter()
        .map(|it| match it {
            AscItem::Symbol(s) => library.resolve(&s.name, dir).map(|r| r.symbol),
            _ => None,
        })
        .collect();
    let conn = Connectivity::build(sch, |i| syms.get(i).and_then(|s| s.as_deref()));
    conn.nets
        .iter()
        .map(|n| NetInfo {
            name: n.name.clone(),
            kind: match n.kind {
                NetKind::Ground => "ground",
                NetKind::Label => "label",
                NetKind::Auto => "auto",
                NetKind::PinOnly => "pin-only",
                NetKind::Unconnected => "unconnected",
                NetKind::Floating => "floating",
            }
            .into(),
            pins: n
                .pins
                .iter()
                .filter_map(|p| {
                    let AscItem::Symbol(inst) = &sch.items[p.item] else {
                        return None;
                    };
                    let sym = syms[p.item].as_ref()?;
                    let pin = sym.pins().nth(p.pin)?;
                    Some(PinInfo {
                        instance: inst.inst_name().to_string(),
                        pin: pin.name().to_string(),
                        at: Some(inst.transform().apply(pin.pos).into()),
                    })
                })
                .collect(),
        })
        .collect()
}

fn pin_role(kind: tspice_netlist::circuit::ElementKind, i: usize, n: usize) -> String {
    use tspice_netlist::circuit::ElementKind::*;
    let names: &[&str] = match kind {
        Diode => &["a", "k"],
        Bjt => &["c", "b", "e", "s"],
        Jfet | Mesfet => &["d", "g", "s"],
        Mosfet => &["d", "g", "s", "b"],
        Vcvs | Vccs | VSwitch => &["+", "-", "c+", "c-"],
        TLine => &["a+", "a-", "b+", "b-"],
        _ if n == 2 => &["+", "-"],
        _ => &[],
    };
    names
        .get(i)
        .map(|s| s.to_string())
        .unwrap_or_else(|| (i + 1).to_string())
}

/// Nets of a netlist (elaborated, flattened) with element terminals.
pub fn netlist_nets(
    text: &str,
    path: &Path,
    config: &SessionConfig,
) -> Result<Vec<NetInfo>, SessionError> {
    let e = pipeline::elaborate_text(text, path, config);
    let Some(r) = e.result else {
        let msgs: Vec<String> = e.diagnostics.iter().map(Diagnostic::render).collect();
        return Err(SessionError::Invalid(msgs.join("\n")));
    };
    let Some(c) = r.circuits.first() else {
        return Ok(Vec::new());
    };
    let mut nets: Vec<NetInfo> = c
        .nodes
        .iter()
        .enumerate()
        .map(|(i, n)| NetInfo {
            name: n.clone(),
            kind: if i == 0 { "ground" } else { "node" }.into(),
            pins: Vec::new(),
        })
        .collect();
    for el in &c.elements {
        for (k, &node) in el.nodes.iter().enumerate() {
            if let Some(n) = nets.get_mut(node as usize) {
                n.pins.push(PinInfo {
                    instance: c
                        .display_names
                        .get(&el.name)
                        .cloned()
                        .unwrap_or_else(|| el.name.clone()),
                    pin: pin_role(el.kind, k, el.nodes.len()),
                    at: None,
                });
            }
        }
    }
    Ok(nets)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tspice-session-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn edit_run_query_undo() {
        let dir = tmp("edit");
        let p = dir.join("rc.asc");
        let mut s = Session::new(SessionConfig::builtin_only());
        let events = s.subscribe();
        let id = s.create(&p, "").unwrap();
        let ops: Vec<Operation> = serde_json::from_value(serde_json::json!([
            {"op": "place_symbol", "symbol": "voltage", "at": {"x": 0, "y": 0}, "attrs": {"Value": "PULSE(0 1 0 1u 1u 1m 2m)"}},
            {"op": "place_symbol", "symbol": "res", "at": {"x": 96, "y": -16}, "orientation": "R90", "attrs": {"Value": "1k"}},
            {"op": "place_symbol", "symbol": "cap", "at": {"x": 160, "y": 0}, "attrs": {"Value": "100n"}},
            {"op": "add_wire", "a": {"x": 0, "y": 16}, "b": {"x": 0, "y": 0}},
            {"op": "add_wire", "a": {"x": 80, "y": 0}, "b": {"x": 176, "y": 0}},
            {"op": "add_flag", "at": {"x": 0, "y": 96}, "name": "0"},
            {"op": "add_flag", "at": {"x": 176, "y": 64}, "name": "0"},
            {"op": "add_flag", "at": {"x": 176, "y": 0}, "name": "out"},
            {"op": "add_flag", "at": {"x": 0, "y": 16}, "name": "in"},
            {"op": "add_text", "at": {"x": 0, "y": 160}, "text": ".tran 5m"}
        ]))
        .unwrap();
        s.apply_all(id, &ops).unwrap();
        let (net, _) = s.netlist(id).unwrap();
        assert!(net.contains("R1 "), "{net}");
        assert!(net.contains(".tran 5m"));
        let nets = s.connectivity(id).unwrap();
        assert!(nets.iter().any(|n| n.name == "out"));
        s.save(id, None).unwrap();
        let sum = s.run(id, &RunOptions::default()).unwrap();
        assert!(sum.ok(), "{sum:?}\n{net}");
        assert!(dir.join("rc.raw").exists());
        assert!(dir.join("rc.net").exists());
        assert!(dir.join("rc.log").exists());
        let r = s.results(id).unwrap();
        assert!(r.signals().iter().any(|n| n == "V(out)"));
        // undo the directive edit and redo it
        let before = s.text(id).unwrap();
        s.apply(
            id,
            &Operation::ReplaceText {
                find: ".tran 5m".into(),
                replace: ".tran 1m".into(),
                count: None,
            },
        )
        .unwrap();
        assert!(s.text(id).unwrap().contains(".tran 1m"));
        s.undo(id).unwrap();
        assert_eq!(s.text(id).unwrap(), before);
        s.redo(id).unwrap();
        assert!(s.text(id).unwrap().contains(".tran 1m"));
        assert!(s.op_log().len() >= ops.len() + 3);
        let evs: Vec<Event> = events.try_iter().collect();
        assert!(
            evs.iter()
                .any(|e| matches!(e, Event::DocumentChanged { .. }))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn background_job_with_progress_and_cancel() {
        let dir = tmp("job");
        let p = dir.join("slow.cir");
        std::fs::write(
            &p,
            "* slow\nV1 in 0 SINE(0 1 1k)\nR1 in out 1k\nC1 out 0 1u\n.tran 0 2 0 1u\n.end\n",
        )
        .unwrap();
        let mut s = Session::new(SessionConfig::builtin_only());
        let rx = s.subscribe();
        let (id, _) = s.open(&p).unwrap();
        let job = s.start_run(id, &RunOptions::default()).unwrap();
        assert!(s.start_run(id, &RunOptions::default()).is_err());
        std::thread::sleep(std::time::Duration::from_millis(200));
        s.cancel(job).unwrap();
        let info = s
            .wait(job, Some(std::time::Duration::from_secs(30)))
            .unwrap();
        assert_eq!(info.state, JobState::Finished);
        assert_eq!(info.summary.as_ref().unwrap().status, RunStatus::Cancelled);
        let evs: Vec<Event> = rx.try_iter().collect();
        assert!(evs.iter().any(|e| matches!(e, Event::JobStarted { .. })));
        assert!(evs.iter().any(|e| matches!(e, Event::JobFinished { .. })));

        // a short run to completion
        s.set_text(
            id,
            "* fast\nV1 in 0 1\nR1 in out 1k\nC1 out 0 1u\n.tran 1m\n.end\n",
        )
        .unwrap();
        let job = s.start_run(id, &RunOptions::default()).unwrap();
        let info = s.wait(job, None).unwrap();
        assert!(info.summary.unwrap().ok());
        assert!(s.results(id).unwrap().main.total_points() > 2);
        let nets = s.connectivity(id).unwrap();
        let out = nets.iter().find(|n| n.name == "out").unwrap();
        assert_eq!(out.pins.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
