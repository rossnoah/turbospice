//! The MCP tool surface over the documents of a running app (live attach).
//!
//! The app owns its documents: they live in its editor, with its undo
//! history, and its Run command simulates them and shows the waveforms.
//! [`LiveBackend`] serves the same tools as [`SessionBackend`] on top of
//! that, through a small request interface to the app's UI ([`Frontend`]):
//!
//! - Before every tool call it takes a snapshot of the open documents (path,
//!   kind, current text, dirty, undo state) and mirrors them into a private
//!   `tspice-session` session. Queries (content, items, netlist,
//!   connectivity, diagnostics, results, waveforms, `.meas`, plots,
//!   symbols, docs) run on the mirror, so they see exactly what is on screen.
//! - Edits (`edit_schematic`, `set_design_content`) are resolved by the
//!   mirror with `tspice-session`'s operations (same schema, same instance
//!   naming and target rules as headless), and each operation's resulting
//!   document is handed to the app, which commits it as its own undo entry
//!   labelled `Agent: …`.
//! - Open, close, save, undo, redo and runs are the app's own commands: a
//!   run is the app's Run (it shows the waveforms there), and its summary is
//!   the engine's.
//!
//! Requests to the app ([`Frontend::request`]):
//!
//! | method | params | result |
//! |---|---|---|
//! | `snapshot` | `{}` | `{active, lib, docs: [{key, path, kind, dirty, canUndo, canRedo, text, readOnly}]}` |
//! | `open` | `{path}` | `{key}` |
//! | `close` | `{key}` | `{}` (no prompt, unsaved edits are dropped) |
//! | `apply` | `{key, steps: [{label, text}], save}` | `{saved: path or null}` |
//! | `save` | `{key, path?}` | `{path}` |
//! | `undo` / `redo` | `{key, save}` | `{label, saved}` (`label` null: nothing to undo) |
//! | `run` | `{key}` | the app's run result, once the run has finished |
//! | `plot` | `{key, signals}` | `{}` (show the traces in the app's waveform view) |

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant, SystemTime};

use serde::Deserialize;
use serde_json::{Value, json};
use tspice_session::pipeline::{OutputFiles, Timing};
use tspice_session::{
    Diagnostic, DocId, DocInfo, FileKind, JobId, JobInfo, JobState, OpLogEntry, Operation,
    RunStatus, RunSummary, Session, SessionConfig, SessionError,
};

use crate::backend::{INSTRUCTIONS, SessionBackend, bool_arg, err, kind_name, str_arg, tool_defs};
use crate::rpc::RpcBackend;
use crate::{Backend, Notifier, ResourceDef, ToolDef, ToolResult};

/// Time allowed for ordinary UI requests.
const UI_TIMEOUT: Duration = Duration::from_secs(30);
/// Time allowed for a run (the tool's own timeout cancels it earlier).
const RUN_TIMEOUT: Duration = Duration::from_secs(24 * 3600);

/// Progress of a run in the app.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RunProgress {
    pub fraction: f64,
    pub x: f64,
    pub x_end: Option<f64>,
    pub step: usize,
    pub steps: usize,
    pub paused: bool,
}

/// The app side of a live session.
pub trait Frontend: Send + Sync {
    /// Ask the app's UI to do something and wait for its answer (see the
    /// module docs for the methods).
    fn request(&self, method: &str, params: Value, timeout: Duration) -> Result<Value, String>;
    /// The session configuration for the app's library settings (`lib` from
    /// the snapshot).
    fn config(&self, _lib: &Value) -> SessionConfig {
        SessionConfig::discover()
    }
    /// Progress of the app's running simulation of `path` (None: not running).
    fn progress(&self, _path: &Path) -> Option<RunProgress> {
        None
    }
    /// The engine summary of the app's last finished run of `path`.
    fn last_summary(&self, _path: &Path) -> Option<RunSummary> {
        None
    }
    /// Stop the app's simulation of `path`; true if one was running.
    fn cancel(&self, _path: &Path) -> bool {
        false
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct FeDoc {
    key: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    dirty: bool,
    #[serde(default)]
    can_undo: bool,
    #[serde(default)]
    can_redo: bool,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    read_only: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct Snapshot {
    #[serde(default)]
    active: Option<String>,
    #[serde(default)]
    lib: Value,
    #[serde(default)]
    docs: Vec<FeDoc>,
}

struct LiveJob {
    id: JobId,
    doc: DocId,
    path: PathBuf,
    started: Instant,
    finished: Option<(f64, RunSummary)>,
}

type Jobs = Arc<Mutex<BTreeMap<JobId, LiveJob>>>;
type Subscribers = Arc<Mutex<Vec<mpsc::Sender<Value>>>>;

/// MCP backend over the documents of a running app.
pub struct LiveBackend {
    fe: Arc<dyn Frontend>,
    mirror: SessionBackend,
    lib: Option<Value>,
    /// App document key → mirror document.
    by_key: HashMap<String, (DocId, PathBuf)>,
    snapshot: Snapshot,
    /// Results file modification time last seen per mirror document.
    raw_seen: HashMap<DocId, Option<SystemTime>>,
    jobs: Jobs,
    next_job: JobId,
    oplog: Vec<OpLogEntry>,
    subscribers: Subscribers,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn now() -> f64 {
    SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// The results file a document's runs write (or the document itself).
fn results_path(path: &Path, kind: FileKind) -> PathBuf {
    match kind {
        FileKind::Results => path.to_path_buf(),
        _ => {
            let mut s = tspice_session::pipeline::output_base(path, None).into_os_string();
            s.push(".raw");
            PathBuf::from(s)
        }
    }
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

fn emit(subs: &Subscribers, ev: tspice_session::Event) {
    let v = serde_json::to_value(ev).unwrap_or(Value::Null);
    lock(subs).retain(|s| s.send(v.clone()).is_ok());
}

/// A summary for a run that the app could not start or finish.
fn failed_summary(path: &Path, status: RunStatus, message: String) -> RunSummary {
    RunSummary {
        input: path.to_path_buf(),
        status,
        error: Some(message.clone()),
        analysis: None,
        steps: 0,
        points: 0,
        variables: 0,
        precision: "single".into(),
        timing: Timing::default(),
        measurements: Vec::new(),
        diagnostics: vec![Diagnostic::error("run", message)],
        files: OutputFiles::default(),
        analyses: Vec::new(),
        selected_analysis: None,
        stopped_at: None,
    }
}

impl LiveBackend {
    pub fn new(fe: Arc<dyn Frontend>) -> LiveBackend {
        let mirror = SessionBackend::new(Session::new(SessionConfig::builtin_only()));
        LiveBackend {
            fe,
            mirror,
            lib: None,
            by_key: HashMap::new(),
            snapshot: Snapshot::default(),
            raw_seen: HashMap::new(),
            jobs: Arc::new(Mutex::new(BTreeMap::new())),
            next_job: 1,
            oplog: Vec::new(),
            subscribers: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn session(&mut self) -> &mut Session {
        &mut self.mirror.session
    }

    /// Mirror the app's open documents.
    fn sync(&mut self) -> Result<(), String> {
        let v = self.fe.request("snapshot", json!({}), UI_TIMEOUT)?;
        let snap: Snapshot =
            serde_json::from_value(v).map_err(|e| format!("bad snapshot from the app: {e}"))?;
        if self.lib.as_ref() != Some(&snap.lib) {
            self.mirror = SessionBackend::new(Session::new(self.fe.config(&snap.lib)));
            self.by_key.clear();
            self.raw_seen.clear();
            self.lib = Some(snap.lib.clone());
        }
        let mut keep = HashSet::new();
        for d in &snap.docs {
            let Some(path) = d
                .path
                .as_deref()
                .filter(|p| !p.is_empty())
                .map(PathBuf::from)
            else {
                continue;
            };
            let Some(kind) = FileKind::of(&path).filter(|k| *k != FileKind::Symbol) else {
                continue;
            };
            let known = self
                .by_key
                .get(&d.key)
                .filter(|(id, p)| *p == path && self.mirror.session.doc(*id).is_ok())
                .map(|(id, _)| *id);
            let id = match known {
                Some(id) => id,
                None => {
                    if let Some((old, _)) = self.by_key.remove(&d.key) {
                        let _ = self.session().close(old);
                    }
                    // The same file open twice in the app maps to one mirror document.
                    if let Some(id) = self.mirror.session.find(&path) {
                        id
                    } else {
                        let r = match (kind, &d.text) {
                            (FileKind::Schematic | FileKind::Netlist, Some(t)) => {
                                self.session().create(&path, t)
                            }
                            _ => self.session().open(&path).map(|(id, _)| id),
                        };
                        match r {
                            Ok(id) => id,
                            Err(_) => continue,
                        }
                    }
                }
            };
            self.by_key.insert(d.key.clone(), (id, path.clone()));
            if let Some(t) = &d.text {
                let _ = self.session().sync_text(id, t, d.dirty);
            }
            keep.insert(id);
            let raw = results_path(&path, kind);
            let m = mtime(&raw);
            if self.raw_seen.get(&id) != Some(&m) {
                let _ = self.session().forget_results(id);
                self.raw_seen.insert(id, m);
            }
        }
        let stale: Vec<DocId> = self
            .mirror
            .session
            .documents()
            .iter()
            .map(|d| d.id)
            .filter(|id| !keep.contains(id))
            .collect();
        for id in stale {
            let _ = self.session().close(id);
            self.raw_seen.remove(&id);
        }
        self.by_key.retain(|_, (id, _)| keep.contains(id));
        if let Some(id) = snap
            .active
            .as_ref()
            .and_then(|k| self.by_key.get(k))
            .map(|(id, _)| *id)
        {
            let _ = self.session().set_active(id);
        }
        self.snapshot = snap;
        Ok(())
    }

    fn key_of(&self, id: DocId) -> Option<String> {
        self.by_key
            .iter()
            .find(|(_, (d, _))| *d == id)
            .map(|(k, _)| k.clone())
    }

    fn fe_doc(&self, id: DocId) -> Option<&FeDoc> {
        let k = self.key_of(id)?;
        self.snapshot.docs.iter().find(|d| d.key == k)
    }

    /// The app's active document (mirror id), when it is one the tools can use.
    fn active(&self) -> Option<DocId> {
        let k = self.snapshot.active.as_ref()?;
        self.by_key.get(k).map(|(id, _)| *id)
    }

    /// The document a tool acts on, open in the app: a path that isn't open
    /// there is opened (so the user sees what the agent works on).
    fn resolve_live(&mut self, a: &Value) -> Result<DocId, String> {
        match str_arg(a, "path").map(str::trim).filter(|p| !p.is_empty()) {
            None => self
                .active()
                .ok_or_else(|| SessionError::NoActive.to_string()),
            Some(p) => {
                if let Some(rest) = p.strip_prefix('#')
                    && let Ok(id) = rest.parse::<DocId>()
                    && self.key_of(id).is_some()
                {
                    return Ok(id);
                }
                if let Some(id) = self.find_open(Path::new(p)) {
                    return Ok(id);
                }
                self.fe.request("open", json!({"path": p}), UI_TIMEOUT)?;
                self.sync()?;
                self.find_open(Path::new(p))
                    .ok_or_else(|| format!("{p} could not be opened in the app"))
            }
        }
    }

    fn find_open(&self, p: &Path) -> Option<DocId> {
        let id = self.mirror.session.find(p)?;
        self.key_of(id).is_some().then_some(id)
    }

    /// An app document for a mutating tool (key, mirror id), refusing read-only views.
    fn editable(&mut self, a: &Value) -> Result<(DocId, String), String> {
        let id = self.resolve_live(a)?;
        let key = self.key_of(id).ok_or("document is not open in the app")?;
        if self.fe_doc(id).is_some_and(|d| d.read_only) {
            return Err("this document is read-only in the app".into());
        }
        Ok((id, key))
    }

    fn check_json(&self, id: DocId) -> Value {
        match self.mirror.session.check(id) {
            Ok(d) => json!(d),
            Err(e) => json!([{"severity": "error", "code": "check", "message": e.to_string()}]),
        }
    }

    fn info(&self, id: DocId) -> Option<DocInfo> {
        let d = self.fe_doc(id)?;
        let i = self.mirror.session.info(id).ok()?;
        let has_results =
            i.has_results || results_path(Path::new(d.path.as_deref()?), i.kind).exists();
        Some(DocInfo {
            id,
            path: PathBuf::from(d.path.as_deref()?),
            kind: i.kind,
            dirty: d.dirty,
            active: self.active() == Some(id),
            can_undo: d.can_undo,
            can_redo: d.can_redo,
            has_results,
        })
    }

    fn log_op(&mut self, doc: DocId, op: Option<Operation>, description: String) {
        let seq = self.oplog.len() as u64 + 1;
        self.oplog.push(OpLogEntry {
            seq,
            doc,
            op,
            description: description.clone(),
            time: now(),
        });
        emit(
            &self.subscribers,
            tspice_session::Event::DocumentChanged {
                doc,
                seq,
                description,
                effect: None,
            },
        );
    }

    /// Hand edited document states to the app as undo entries.
    fn commit(&self, key: &str, steps: Vec<Value>, save: bool) -> Result<Value, String> {
        let r = self.fe.request(
            "apply",
            json!({"key": key, "steps": steps, "save": save}),
            UI_TIMEOUT,
        )?;
        Ok(r.get("saved").cloned().unwrap_or(Value::Null))
    }

    fn job_info(&self, j: &LiveJob) -> JobInfo {
        let p = if j.finished.is_none() {
            self.fe.progress(&j.path)
        } else {
            None
        };
        JobInfo {
            id: j.id,
            doc: j.doc,
            path: j.path.clone(),
            state: if j.finished.is_some() {
                JobState::Finished
            } else {
                JobState::Running
            },
            progress: match &j.finished {
                Some(_) => 1.0,
                None => p.map_or(0.0, |p| p.fraction),
            },
            x: p.map_or(0.0, |p| p.x),
            elapsed_s: j
                .finished
                .as_ref()
                .map_or(j.started.elapsed().as_secs_f64(), |f| f.0),
            summary: j.finished.as_ref().map(|f| f.1.clone()),
            step: p.map_or(0, |p| p.step),
            steps: p.map_or(0, |p| p.steps),
            x_end: p.and_then(|p| p.x_end),
            paused: p.is_some_and(|p| p.paused),
        }
    }

    fn start_run(&mut self, id: DocId) -> Result<JobId, String> {
        let key = self.key_of(id).ok_or("document is not open in the app")?;
        let info = self.mirror.session.info(id).map_err(|e| e.to_string())?;
        if info.kind == FileKind::Results {
            return Err("cannot simulate a results file".into());
        }
        let path = info.path.clone();
        let fe_path = self
            .fe_doc(id)
            .and_then(|d| d.path.clone())
            .map(PathBuf::from)
            .unwrap_or(path);
        if let Some(j) = lock(&self.jobs)
            .values()
            .find(|j| j.doc == id && j.finished.is_none())
        {
            return Err(format!(
                "document {id} is already simulating (job {})",
                j.id
            ));
        }
        if self.fe.progress(&fe_path).is_some() {
            return Err(format!("{} is already simulating", fe_path.display()));
        }
        let job = self.next_job;
        self.next_job += 1;
        lock(&self.jobs).insert(
            job,
            LiveJob {
                id: job,
                doc: id,
                path: fe_path.clone(),
                started: Instant::now(),
                finished: None,
            },
        );
        emit(
            &self.subscribers,
            tspice_session::Event::JobStarted { job, doc: id },
        );
        let (fe, jobs, subs) = (self.fe.clone(), self.jobs.clone(), self.subscribers.clone());
        std::thread::spawn(move || {
            let r = fe.request("run", json!({"key": key}), RUN_TIMEOUT);
            let summary = match r {
                Ok(v) => fe
                    .last_summary(&fe_path)
                    .unwrap_or_else(|| summary_from_app(&fe_path, &v)),
                Err(e) => failed_summary(&fe_path, RunStatus::Invalid, e),
            };
            let status = summary.status;
            if let Some(j) = lock(&jobs).get_mut(&job) {
                j.finished = Some((j.started.elapsed().as_secs_f64(), summary));
            }
            emit(
                &subs,
                tspice_session::Event::JobFinished {
                    job,
                    doc: id,
                    status,
                },
            );
        });
        Ok(job)
    }

    fn latest_job(&self, doc: DocId) -> Option<JobId> {
        lock(&self.jobs)
            .values()
            .filter(|j| j.doc == doc)
            .map(|j| j.id)
            .max()
    }

    fn call(&mut self, name: &str, a: &Value, n: &dyn Notifier) -> Result<ToolResult, String> {
        // Tools that don't depend on the documents.
        if matches!(
            name,
            "search_symbols" | "get_symbol" | "list_reference_docs" | "get_reference_doc"
        ) {
            if self.lib.is_none() {
                self.sync()?;
            }
            return Ok(self.mirror.call_tool(name, a.clone(), n));
        }
        if name == "get_operation_log" {
            return Ok(ToolResult::json(json!({"log": self.oplog})));
        }
        self.sync()?;
        let se = |e: SessionError| e.to_string();
        Ok(match name {
            "list_designs" => {
                let mut ids: Vec<DocId> = self.by_key.values().map(|(id, _)| *id).collect();
                ids.sort();
                ids.dedup();
                let designs: Vec<DocInfo> = ids.iter().filter_map(|&id| self.info(id)).collect();
                ToolResult::json(json!({"designs": designs}))
            }
            "get_active_design" => match self.active().and_then(|id| self.info(id)) {
                Some(i) => ToolResult::json(
                    json!({"id": i.id, "path": i.path, "type": kind_name(i.kind), "dirty": i.dirty}),
                ),
                None => ToolResult::json(json!({"path": "", "type": ""})),
            },
            "open_design" => {
                let p = str_arg(a, "path").ok_or("missing 'path'")?;
                let already = self.find_open(Path::new(p)).is_some();
                self.fe.request("open", json!({"path": p}), UI_TIMEOUT)?;
                self.sync()?;
                let id = self
                    .find_open(Path::new(p))
                    .ok_or_else(|| format!("the app could not open {p} as a design"))?;
                let i = self.info(id).ok_or("document is not open in the app")?;
                ToolResult::json(json!({
                    "id": id, "path": i.path, "type": kind_name(i.kind),
                    "status": "ok", "already_open": already,
                }))
            }
            "create_design" => {
                let p = str_arg(a, "path").ok_or("missing 'path'")?;
                if Path::new(p).exists() {
                    return Err(format!("{p} already exists; use open_design"));
                }
                // Write it with the session (canonical file), then open it in the app.
                let mut scratch = Session::new(SessionConfig::builtin_only());
                let sid = scratch
                    .create(p, str_arg(a, "text").unwrap_or(""))
                    .map_err(se)?;
                let path = scratch.save(sid, None).map_err(se)?;
                self.fe.request("open", json!({"path": p}), UI_TIMEOUT)?;
                self.sync()?;
                let id = self
                    .find_open(Path::new(p))
                    .ok_or_else(|| format!("the app could not open {p}"))?;
                ToolResult::json(json!({"id": id, "path": path, "status": "ok"}))
            }
            "close_design" => {
                let id = self.resolve_live(a)?;
                let key = self.key_of(id).ok_or("document is not open in the app")?;
                self.fe.request("close", json!({"key": key}), UI_TIMEOUT)?;
                self.sync()?;
                ToolResult::json(json!({"status": "ok", "closed": id}))
            }
            "set_design_content" => {
                let text = str_arg(a, "text").ok_or("missing 'text'")?;
                let (id, key) = self.editable(a)?;
                if self.mirror.session.text(id).map_err(se)? == text {
                    return Ok(ToolResult::json(json!({"status": "unchanged"})));
                }
                let effect = self.session().set_text(id, text).map_err(se)?;
                let new_text = self.mirror.session.text(id).map_err(se)?;
                let saved = self.commit(
                    &key,
                    vec![json!({"label": "Agent: set content", "text": new_text})],
                    bool_arg(a, "save", true),
                )?;
                self.log_op(
                    id,
                    Some(Operation::SetText {
                        text: text.to_string(),
                    }),
                    effect.description,
                );
                ToolResult::json(
                    json!({"status": "ok", "saved": saved, "diagnostics": self.check_json(id)}),
                )
            }
            "edit_schematic" => {
                let ops: Vec<Operation> =
                    serde_json::from_value(a.get("operations").cloned().unwrap_or(Value::Null))
                        .map_err(|e| format!("invalid 'operations': {e}"))?;
                let (id, key) = self.editable(a)?;
                let mut effects = Vec::new();
                let mut steps = Vec::new();
                let mut error = None;
                for (k, op) in ops.iter().enumerate() {
                    match self.session().apply(id, op) {
                        Ok(e) => {
                            let what = match &e.inst_name {
                                Some(inst) if matches!(op, Operation::PlaceSymbol { .. }) => {
                                    format!("place {inst}")
                                }
                                _ => e.description.clone(),
                            };
                            let text = self.mirror.session.text(id).map_err(se)?;
                            steps.push(json!({"label": format!("Agent: {what}"), "text": text}));
                            effects.push(e);
                        }
                        Err(e) => {
                            error = Some(format!("operation {k} ({}) failed: {e}", op.describe()));
                            break;
                        }
                    }
                }
                let saved = if steps.is_empty() {
                    Value::Null
                } else {
                    self.commit(&key, steps, bool_arg(a, "save", true))?
                };
                for (op, e) in ops.iter().zip(&effects) {
                    self.log_op(id, Some(op.clone()), e.description.clone());
                }
                let v = json!({
                    "applied": effects.len(),
                    "effects": effects,
                    "error": error,
                    "saved": saved,
                    "diagnostics": self.check_json(id),
                });
                ToolResult {
                    is_error: error.is_some(),
                    ..ToolResult::json(v)
                }
            }
            "undo" | "redo" => {
                let (id, key) = self.editable(a)?;
                let r = self.fe.request(
                    name,
                    json!({"key": key, "save": bool_arg(a, "save", true)}),
                    UI_TIMEOUT,
                )?;
                let label = r
                    .get("label")
                    .and_then(Value::as_str)
                    .ok_or_else(|| format!("nothing to {name}"))?;
                let msg = format!("{name} {label}");
                self.log_op(id, None, msg.clone());
                ToolResult::json(json!({"status": "ok", "message": msg, "saved": r.get("saved")}))
            }
            "save_design" => {
                let id = self.resolve_live(a)?;
                let key = self.key_of(id).ok_or("document is not open in the app")?;
                let r = self.fe.request(
                    "save",
                    json!({"key": key, "path": str_arg(a, "save_as")}),
                    UI_TIMEOUT,
                )?;
                ToolResult::json(json!({"status": "ok", "path": r.get("path")}))
            }
            "get_diagnostics" => {
                let id = self
                    .mirror
                    .session
                    .resolve(str_arg(a, "path"))
                    .map_err(se)?;
                let path = self.mirror.session.info(id).map_err(se)?.path;
                let fe_path = self
                    .fe_doc(id)
                    .and_then(|d| d.path.clone())
                    .map(PathBuf::from)
                    .unwrap_or(path);
                let last = self.fe.last_summary(&fe_path).map(|s| s.diagnostics);
                ToolResult::json(json!({"check": self.check_json(id), "last_run": last}))
            }
            "run_simulation" => {
                let id = self.resolve_live(a)?;
                let job = self.start_run(id)?;
                if !bool_arg(a, "wait", true) {
                    return Ok(ToolResult::json(
                        json!({"result": true, "job": job, "status": "running"}),
                    ));
                }
                let timeout = a.get("timeout_s").and_then(Value::as_f64).unwrap_or(300.0);
                let token = a.get("_meta").and_then(|m| m.get("progressToken")).cloned();
                let t0 = Instant::now();
                let mut last = -1.0;
                let mut cancelled = false;
                let summary = loop {
                    let (path, done) = {
                        let jobs = lock(&self.jobs);
                        let j = jobs.get(&job).ok_or("job vanished")?;
                        (j.path.clone(), j.finished.as_ref().map(|f| f.1.clone()))
                    };
                    if let Some(s) = done {
                        break s;
                    }
                    if let (Some(t), Some(p)) = (&token, self.fe.progress(&path))
                        && p.fraction - last >= 0.01
                    {
                        last = p.fraction;
                        n.notify(
                            "notifications/progress",
                            json!({"progressToken": t, "progress": (p.fraction * 100.0).round(), "total": 100, "message": format!("x = {:.6e}", p.x)}),
                        );
                    }
                    if !cancelled && t0.elapsed().as_secs_f64() > timeout {
                        cancelled = true;
                        self.fe.cancel(&path);
                    }
                    std::thread::sleep(Duration::from_millis(25));
                };
                let ok = summary.ok();
                let v = json!({"result": ok, "job": job, "summary": summary});
                ToolResult {
                    is_error: !ok,
                    ..ToolResult::json(v)
                }
            }
            "get_simulation_status" | "cancel_simulation" => {
                let job = match a.get("job").and_then(Value::as_u64) {
                    Some(j) => Some(j),
                    None if str_arg(a, "path").is_some() || name == "cancel_simulation" => {
                        let id = self.resolve_live(a)?;
                        match self.latest_job(id) {
                            Some(j) => Some(j),
                            None if name == "cancel_simulation" => {
                                // A run the user started in the app.
                                let p = self.fe_doc(id).and_then(|d| d.path.clone());
                                if let Some(p) = p
                                    && self.fe.cancel(Path::new(&p))
                                {
                                    return Ok(ToolResult::json(json!({"status": "ok"})));
                                }
                                return Err("no simulation to cancel".into());
                            }
                            None => None,
                        }
                    }
                    None => None,
                };
                if name == "cancel_simulation" {
                    let j = job.ok_or("no simulation to cancel")?;
                    let path = lock(&self.jobs)
                        .get(&j)
                        .map(|j| j.path.clone())
                        .ok_or_else(|| format!("no job {j}"))?;
                    self.fe.cancel(&path);
                    return Ok(ToolResult::json(json!({"status": "ok", "job": j})));
                }
                match job {
                    Some(j) => {
                        let info = {
                            let jobs = lock(&self.jobs);
                            let lj = jobs.get(&j).ok_or_else(|| format!("no job {j}"))?;
                            self.job_info(lj)
                        };
                        ToolResult::json(
                            json!({"result": info.state == JobState::Running, "job": info}),
                        )
                    }
                    None => {
                        let jobs: Vec<JobInfo> = {
                            let jobs = lock(&self.jobs);
                            jobs.values().map(|j| self.job_info(j)).collect()
                        };
                        let running = jobs.iter().any(|j| j.state == JobState::Running);
                        ToolResult::json(json!({"result": running, "jobs": jobs}))
                    }
                }
            }
            "plot_waveforms" => {
                let r = self.mirror.call_tool(name, a.clone(), n);
                // Show the same traces in the app's waveform view (best effort).
                if !r.is_error
                    && let Ok(id) = self.mirror.session.resolve(str_arg(a, "path"))
                    && let Some(key) = self.key_of(id)
                {
                    let _ = self.fe.request(
                        "plot",
                        json!({"key": key, "signals": a.get("signals")}),
                        Duration::from_secs(5),
                    );
                }
                r
            }
            // Queries: the mirror holds what the app shows.
            _ => self.mirror.call_tool(name, a.clone(), n),
        })
    }
}

/// A summary from the app's own run result (when the engine's is unavailable).
fn summary_from_app(path: &Path, v: &Value) -> RunSummary {
    let status = v
        .get("status")
        .and_then(|s| serde_json::from_value::<RunStatus>(s.clone()).ok())
        .unwrap_or(if v["ok"].as_bool() == Some(true) {
            RunStatus::Ok
        } else {
            RunStatus::Failed
        });
    let mut s = failed_summary(
        path,
        status,
        v["error"].as_str().unwrap_or_default().to_string(),
    );
    if s.error.as_deref() == Some("") {
        s.error = None;
        s.diagnostics.clear();
    }
    if let Some(d) = v
        .get("diagnostics")
        .and_then(|d| serde_json::from_value::<Vec<Diagnostic>>(d.clone()).ok())
    {
        s.diagnostics = d;
    }
    s.analysis = v["analysis"].as_str().map(str::to_string);
    s.steps = v["steps"].as_u64().unwrap_or(0) as usize;
    s.points = v["points"].as_u64().unwrap_or(0) as usize;
    s.timing.total_ms = v["elapsedMs"].as_f64().unwrap_or(0.0);
    s.files.raw = v["rawPath"].as_str().map(PathBuf::from);
    s.files.op_raw = v["opRawPath"].as_str().map(PathBuf::from);
    s.files.log = v["logPath"].as_str().map(PathBuf::from);
    if let Some(m) = v
        .get("measurements")
        .and_then(|m| serde_json::from_value(m.clone()).ok())
    {
        s.measurements = m;
    }
    s
}

impl Backend for LiveBackend {
    fn server_name(&self) -> &str {
        "tspice"
    }

    fn instructions(&self) -> Option<String> {
        Some(format!(
            "{INSTRUCTIONS} Attached to the running TurboSpice app: tools work on its open documents, \
edits show on its canvas (undoable there) and runs show their waveforms in it."
        ))
    }

    fn tools(&self) -> Vec<ToolDef> {
        tool_defs()
    }

    fn call_tool(&mut self, name: &str, args: Value, notifier: &dyn Notifier) -> ToolResult {
        let args = if args.is_null() { json!({}) } else { args };
        match self.call(name, &args, notifier) {
            Ok(r) => r,
            Err(e) => err(e),
        }
    }

    fn resources(&self) -> Vec<ResourceDef> {
        self.mirror.resources()
    }

    fn read_resource(&mut self, uri: &str) -> Option<(String, String)> {
        self.mirror.read_resource(uri)
    }
}

impl RpcBackend for LiveBackend {
    fn subscribe(&mut self) -> Option<Box<dyn Iterator<Item = Value> + Send>> {
        let (tx, rx) = mpsc::channel();
        lock(&self.subscribers).push(tx);
        Some(Box::new(rx.into_iter()))
    }
}

/// A [`Frontend`] that keeps its documents in a `tspice-session` session:
/// a stand-in for the app in tests (of this crate and of the CLI).
#[doc(hidden)]
pub mod testing {
    use super::*;

    /// Undo and redo labels of one document.
    type UndoLabels = (Vec<String>, Vec<String>);

    pub struct SessionFrontend {
        pub session: Mutex<Session>,
        summaries: Mutex<HashMap<PathBuf, RunSummary>>,
        /// Undo labels per document, as the app's history keeps them.
        labels: Mutex<HashMap<DocId, UndoLabels>>,
        /// Every request received (method names), for assertions.
        pub requests: Mutex<Vec<String>>,
    }

    impl Default for SessionFrontend {
        fn default() -> Self {
            SessionFrontend {
                session: Mutex::new(Session::new(SessionConfig::builtin_only())),
                summaries: Mutex::new(HashMap::new()),
                labels: Mutex::new(HashMap::new()),
                requests: Mutex::new(Vec::new()),
            }
        }
    }

    fn key(id: DocId) -> String {
        format!("doc{id}")
    }

    fn id_of(p: &Value) -> Result<DocId, String> {
        p["key"]
            .as_str()
            .and_then(|k| k.strip_prefix("doc"))
            .and_then(|k| k.parse().ok())
            .ok_or_else(|| "bad key".to_string())
    }

    impl SessionFrontend {
        /// The undo labels of a document, oldest first.
        pub fn undo_labels(&self, path: &Path) -> Vec<String> {
            let s = lock(&self.session);
            let Some(id) = s.find(path) else {
                return Vec::new();
            };
            lock(&self.labels)
                .get(&id)
                .map(|l| l.0.clone())
                .unwrap_or_default()
        }
    }

    impl Frontend for SessionFrontend {
        fn request(&self, method: &str, p: Value, _t: Duration) -> Result<Value, String> {
            lock(&self.requests).push(method.to_string());
            let se = |e: SessionError| e.to_string();
            match method {
                "snapshot" => {
                    let s = lock(&self.session);
                    let labels = lock(&self.labels);
                    let docs: Vec<Value> = s
                        .documents()
                        .iter()
                        .map(|d| {
                            let l = labels.get(&d.id);
                            json!({
                                "key": key(d.id), "path": d.path, "kind": kind_name(d.kind),
                                "dirty": d.dirty, "canUndo": l.is_some_and(|l| !l.0.is_empty()),
                                "canRedo": l.is_some_and(|l| !l.1.is_empty()),
                                "text": s.text(d.id).ok(),
                            })
                        })
                        .collect();
                    Ok(json!({"active": s.active().map(key), "lib": {}, "docs": docs}))
                }
                "open" => {
                    let mut s = lock(&self.session);
                    let (id, _) = s.open(p["path"].as_str().unwrap_or("")).map_err(se)?;
                    Ok(json!({"key": key(id)}))
                }
                "close" => {
                    lock(&self.session).close(id_of(&p)?).map_err(se)?;
                    Ok(json!({}))
                }
                "apply" => {
                    let id = id_of(&p)?;
                    let mut s = lock(&self.session);
                    for st in p["steps"].as_array().cloned().unwrap_or_default() {
                        let text = st["text"].as_str().unwrap_or("");
                        if s.text(id).map_err(se)? != text {
                            s.set_text(id, text).map_err(se)?;
                        }
                        let mut l = lock(&self.labels);
                        let e = l.entry(id).or_default();
                        e.0.push(st["label"].as_str().unwrap_or("").to_string());
                        e.1.clear();
                    }
                    let saved = if p["save"].as_bool() == Some(true) {
                        Some(s.save(id, None).map_err(se)?)
                    } else {
                        None
                    };
                    Ok(json!({"saved": saved}))
                }
                "save" => {
                    let id = id_of(&p)?;
                    let path = p["path"].as_str().map(PathBuf::from);
                    let out = lock(&self.session).save(id, path.as_deref()).map_err(se)?;
                    Ok(json!({"path": out}))
                }
                "undo" | "redo" => {
                    let id = id_of(&p)?;
                    let mut s = lock(&self.session);
                    let mut l = lock(&self.labels);
                    let e = l.entry(id).or_default();
                    let (from, to) = if method == "undo" {
                        (&mut e.0, &mut e.1)
                    } else {
                        (&mut e.1, &mut e.0)
                    };
                    let Some(label) = from.pop() else {
                        return Ok(json!({"label": null}));
                    };
                    to.push(label.clone());
                    if method == "undo" {
                        s.undo(id).map_err(se)?;
                    } else {
                        s.redo(id).map_err(se)?;
                    }
                    if p["save"].as_bool() == Some(true) {
                        s.save(id, None).map_err(se)?;
                    }
                    Ok(json!({"label": label}))
                }
                "run" => {
                    let id = id_of(&p)?;
                    let mut s = lock(&self.session);
                    let sum = s
                        .run(id, &tspice_session::RunOptions::default())
                        .map_err(se)?;
                    let path = s.info(id).map_err(se)?.path;
                    lock(&self.summaries).insert(path, sum.clone());
                    Ok(json!({"ok": sum.ok(), "status": sum.status}))
                }
                "plot" => Ok(json!({})),
                _ => Err(format!("unknown request {method}")),
            }
        }

        fn last_summary(&self, path: &Path) -> Option<RunSummary> {
            let s = lock(&self.summaries);
            s.get(path).cloned().or_else(|| {
                let c = std::fs::canonicalize(path).ok()?;
                s.get(&c).cloned()
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::SessionFrontend;
    use super::*;

    struct Quiet;
    impl Notifier for Quiet {
        fn notify(&self, _: &str, _: Value) {}
    }

    fn call(b: &mut LiveBackend, name: &str, args: Value) -> Value {
        let r = b.call_tool(name, args, &Quiet);
        let v = r.structured.clone().unwrap_or(Value::Null);
        assert!(!r.is_error, "{name} failed: {:?}", r.content);
        v
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("tspice-live-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::canonicalize(&d).unwrap()
    }

    #[test]
    fn same_tools_as_headless() {
        let b = LiveBackend::new(Arc::new(SessionFrontend::default()));
        let live: Vec<String> = b.tools().into_iter().map(|t| t.name).collect();
        let headless: Vec<String> =
            SessionBackend::new(Session::new(SessionConfig::builtin_only()))
                .tools()
                .into_iter()
                .map(|t| t.name)
                .collect();
        assert_eq!(live, headless);
        assert_eq!(live.len(), 32);
    }

    #[test]
    fn edits_go_through_the_app_with_labels() {
        let dir = tmp("edit");
        let fe = Arc::new(SessionFrontend::default());
        let mut b = LiveBackend::new(fe.clone());
        let p = dir.join("rc.asc");
        let c = call(&mut b, "create_design", json!({"path": p}));
        assert_eq!(c["status"], "ok");
        // The app opened it and it is the active design.
        let act = call(&mut b, "get_active_design", json!({}));
        assert_eq!(act["type"], "schematic");
        let e = call(
            &mut b,
            "edit_schematic",
            json!({"operations": [
                {"op": "place_symbol", "symbol": "res", "at": {"x": 160, "y": 96}},
                {"op": "add_flag", "name": "0", "at": {"x": 176, "y": 192}},
            ]}),
        );
        assert_eq!(e["applied"], 2);
        assert_eq!(e["effects"][0]["inst_name"], "R1");
        assert_eq!(
            fe.undo_labels(&p),
            vec!["Agent: place R1".to_string(), "Agent: label 0".to_string()]
        );
        // The app's document has the edit (and it was saved).
        let on_disk = std::fs::read_to_string(&p).unwrap();
        assert!(on_disk.contains("SYMBOL res 160 96"), "{on_disk}");
        // Content reads come from what the app holds.
        let t = call(&mut b, "get_design_content", json!({}));
        assert!(t["text"].as_str().unwrap().contains("FLAG 176 192 0"));
        let d = call(&mut b, "list_designs", json!({}));
        assert_eq!(d["designs"].as_array().unwrap().len(), 1);
        assert_eq!(d["designs"][0]["can_undo"], true);
        // Undo is the app's undo.
        let u = call(&mut b, "undo", json!({}));
        assert_eq!(u["message"], "undo Agent: label 0");
        let t = call(&mut b, "get_design_content", json!({}));
        assert!(!t["text"].as_str().unwrap().contains("FLAG"));
        let log = call(&mut b, "get_operation_log", json!({}));
        assert_eq!(log["log"].as_array().unwrap().len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn user_edits_in_the_app_are_seen() {
        let dir = tmp("sync");
        let p = dir.join("n.cir");
        std::fs::write(&p, "* t\nR1 a 0 1k\n.op\n.end\n").unwrap();
        let fe = Arc::new(SessionFrontend::default());
        let mut b = LiveBackend::new(fe.clone());
        call(&mut b, "open_design", json!({"path": p}));
        // The user types in the app.
        {
            let mut s = lock(&fe.session);
            let id = s.find(&p).unwrap();
            s.set_text(id, "* t\nR1 a 0 2k\nV1 a 0 1\n.op\n.end\n")
                .unwrap();
        }
        let t = call(&mut b, "get_design_content", json!({}));
        assert!(t["text"].as_str().unwrap().contains("2k"));
        let n = call(&mut b, "get_netlist", json!({}));
        assert!(n["text"].as_str().unwrap().contains("V1"));
        let d = call(&mut b, "list_designs", json!({}));
        assert_eq!(d["designs"][0]["dirty"], true);
        // The app closes it: the agent no longer sees it.
        {
            let mut s = lock(&fe.session);
            let id = s.find(&p).unwrap();
            s.close(id).unwrap();
        }
        let d = call(&mut b, "list_designs", json!({}));
        assert!(d["designs"].as_array().unwrap().is_empty());
        let r = b.call_tool("get_design_content", json!({}), &Quiet);
        assert!(r.is_error);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn runs_happen_in_the_app_and_results_are_read_back() {
        let dir = tmp("run");
        let p = dir.join("rc.cir");
        std::fs::write(
            &p,
            "* rc\nV1 in 0 PULSE(0 1 0 1u 1u 1 2)\nR1 in out 1k\nC1 out 0 1u\n.tran 5m\n.end\n",
        )
        .unwrap();
        let fe = Arc::new(SessionFrontend::default());
        let mut b = LiveBackend::new(fe.clone());
        call(&mut b, "open_design", json!({"path": p}));
        let r = call(&mut b, "run_simulation", json!({}));
        assert_eq!(r["result"], true, "{r}");
        assert_eq!(r["summary"]["status"], "ok");
        assert!(lock(&fe.requests).iter().any(|m| m == "run"));
        let info = call(&mut b, "get_raw_info", json!({}));
        assert_eq!(info["analysis"], "Transient Analysis");
        let st = call(&mut b, "get_signal_stats", json!({"signals": ["V(out)"]}));
        let fin = st["stats"][0]["final"].as_f64().unwrap();
        assert!((fin - 0.9933).abs() < 0.01, "{st}");
        let s = call(&mut b, "get_simulation_status", json!({"job": r["job"]}));
        assert_eq!(s["job"]["state"], "finished");
        // A second run replaces the results the mirror had cached.
        {
            let mut s = lock(&fe.session);
            let id = s.find(&p).unwrap();
            s.set_text(
                id,
                "* rc\nV1 in 0 PULSE(0 2 0 1u 1u 1 2)\nR1 in out 1k\nC1 out 0 1u\n.tran 5m\n.end\n",
            )
            .unwrap();
            s.save(id, None).unwrap();
        }
        std::thread::sleep(Duration::from_millis(20));
        call(&mut b, "run_simulation", json!({}));
        let st = call(&mut b, "get_signal_stats", json!({"signals": ["V(out)"]}));
        let fin = st["stats"][0]["final"].as_f64().unwrap();
        assert!((fin - 1.9866).abs() < 0.02, "{st}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
