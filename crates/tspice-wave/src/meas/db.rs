//! The `.meas` SQLite database (`<base>.db`), with LTspice 26.1.1's schema.
//!
//! ```sql
//! CREATE TABLE schema (version TEXT);
//! CREATE TABLE Parameters (Key INTEGER NOT NULL UNIQUE PRIMARY KEY ASC, Name TEXT);
//! CREATE TABLE Steps (Step INTEGER NOT NULL, Key INTEGER NOT NULL, Value REAL);
//! CREATE TABLE Measurements (ID INTEGER NOT NULL UNIQUE, Name TEXT, Expression TEXT,  Type INTEGER NOT NULL, Complex INTEGER NOT NULL, Format INTEGER,  Digits INTEGER NOT NULL);
//! CREATE TABLE Results (ID INTEGER NOT NULL, Step INTEGER, Re REAL,  Im REAL, 'FROM' REAL, 'TO' REAL, 'AT' REAL, Success INTEGER NOT NULL);
//! ```
//!
//! Row conventions observed from the oracle: unstepped results use `Step = 1`;
//! `Parameters`/`Steps` are empty without `.step`; a stepped `temp` is named
//! `temperature`; `Format` is NULL for real measurements; `Expression` is NULL
//! for TRIG/TARG measurements; AC AVG/RMS/INTEG store `Im = 0.0` with `Complex = 0`.

use super::{MeasKind, MeasOptions, MeasResult, MeasStatement, RangeOp};
use rusqlite::{Connection, params};
use std::path::Path;

const DDL: &str = "\
DROP TABLE IF EXISTS Schema; DROP TABLE IF EXISTS Parameters; DROP TABLE IF EXISTS Steps;
DROP TABLE IF EXISTS Measurements; DROP TABLE IF EXISTS Results;
CREATE TABLE schema (version TEXT);
CREATE TABLE Parameters (Key INTEGER NOT NULL UNIQUE PRIMARY KEY ASC, Name TEXT);
CREATE TABLE Steps (Step INTEGER NOT NULL, Key INTEGER NOT NULL, Value REAL);
CREATE TABLE Measurements (ID INTEGER NOT NULL UNIQUE, Name TEXT, Expression TEXT,  Type INTEGER NOT NULL, Complex INTEGER NOT NULL, Format INTEGER,  Digits INTEGER NOT NULL);
CREATE TABLE Results (ID INTEGER NOT NULL, Step INTEGER, Re REAL,  Im REAL, 'FROM' REAL, 'TO' REAL, 'AT' REAL, Success INTEGER NOT NULL);
INSERT INTO schema (version) VALUES('1.0');
";

/// Is the measurement reported as complex in AC?
fn complex_kind(stmt: &MeasStatement, ac: bool) -> bool {
    ac && match &stmt.kind {
        MeasKind::Find { .. } | MeasKind::Param(_) => true,
        MeasKind::Range {
            op: Some((op, _)), ..
        } => matches!(op, RangeOp::Max | RangeOp::Min | RangeOp::Pp),
        _ => false,
    }
}

/// Write the measurement database.
///
/// `steps[i]` are the `.step` parameters of run `i` (empty for unstepped),
/// `results[i]` the results of run `i`, in statement order.
pub fn write_db(
    path: impl AsRef<Path>,
    stmts: &[MeasStatement],
    steps: &[Vec<(String, f64)>],
    results: &[Vec<MeasResult>],
    opts: &MeasOptions,
    ac: bool,
) -> rusqlite::Result<()> {
    let path = path.as_ref();
    let _ = std::fs::remove_file(path);
    let mut c = Connection::open(path)?;
    c.execute_batch(DDL)?;
    let tx = c.transaction()?;
    // Parameters / Steps
    let stepped = steps.len() > 1 || steps.iter().any(|s| !s.is_empty());
    if stepped {
        let mut names: Vec<String> = Vec::new();
        for s in steps {
            for (k, _) in s {
                let n = db_param_name(k);
                if !names.contains(&n) {
                    names.push(n);
                }
            }
        }
        for (i, n) in names.iter().enumerate() {
            tx.execute(
                "INSERT INTO Parameters (Key, Name) VALUES(?1, ?2)",
                params![i as i64 + 1, n],
            )?;
        }
        for (si, s) in steps.iter().enumerate() {
            for (k, v) in s {
                let key = names
                    .iter()
                    .position(|n| *n == db_param_name(k))
                    .expect("known") as i64
                    + 1;
                tx.execute(
                    "INSERT INTO Steps (Step, Key, Value) VALUES(?1, ?2, ?3)",
                    params![si as i64 + 1, key, v],
                )?;
            }
        }
    }
    // Measurements: only those that produced results (analysis filter)
    let first = results.first().cloned().unwrap_or_default();
    let mut ids = Vec::new();
    for (i, r) in first.iter().enumerate() {
        let Some(st) = stmts.iter().find(|s| s.name == r.name) else {
            continue;
        };
        let id = i as i64 + 1;
        ids.push((st, id));
        let cplx = complex_kind(st, ac);
        let format: Option<i64> = cplx.then(|| opts.cplxfmt.db_code());
        tx.execute(
            "INSERT INTO Measurements (ID, Name, Expression, Type, Complex, Format, Digits) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, st.name, st.display_expr(), st.db_type(), i64::from(cplx), format, opts.digits as i64],
        )?;
    }
    for (step, rs) in results.iter().enumerate() {
        for (st, id) in &ids {
            let Some(r) = rs.iter().find(|r| r.name == st.name) else {
                continue;
            };
            let cplx = complex_kind(st, ac);
            let is_when = matches!(st.kind, MeasKind::When(_));
            let range_with_op = matches!(&st.kind, MeasKind::Range { op: Some(_), .. });
            let (re, im) = match (r.success, r.value) {
                (true, Some(v)) if !is_when => {
                    let im = if cplx || (ac && range_with_op) {
                        Some(v.im)
                    } else {
                        None
                    };
                    (Some(v.re), im)
                }
                _ => (None, None),
            };
            let at = if r.success {
                r.at
            } else {
                match &st.kind {
                    // LTspice stores AT=0 for a failed FIND ... WHEN, the requested x for FIND ... AT
                    MeasKind::Find { when: Some(_), .. } => Some(0.0),
                    MeasKind::Find { at: Some(_), .. } => r.at,
                    _ => None,
                }
            };
            let (from, to) = if r.success {
                (r.from, r.to)
            } else if matches!(&st.kind, MeasKind::Range { trig, targ, .. } if trig.is_some() || targ.is_some())
            {
                (Some(0.0), Some(0.0))
            } else {
                (None, None)
            };
            tx.execute(
                "INSERT INTO Results (ID, Step, Re, Im, 'FROM', 'TO', 'AT', Success) VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![id, step as i64 + 1, re, im, from, to, at, i64::from(r.success)],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

fn db_param_name(k: &str) -> String {
    let l = k.to_lowercase();
    if l == "temp" { "temperature".into() } else { l }
}

/// One row of `Results` joined with its measurement, as read back from a `.db`.
#[derive(Debug, Clone, PartialEq)]
pub struct DbResult {
    pub id: i64,
    pub name: String,
    pub expression: Option<String>,
    pub mtype: i64,
    pub complex: bool,
    pub step: i64,
    pub re: Option<f64>,
    pub im: Option<f64>,
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub at: Option<f64>,
    pub success: bool,
}

impl DbResult {
    /// The headline number: `AT` for WHEN, otherwise `Re`.
    pub fn primary(&self) -> Option<f64> {
        if self.mtype == 3 { self.at } else { self.re }
    }
}

/// `(step number, [(parameter, value)])` from the `Steps` table.
pub type StepParams = (i64, Vec<(String, f64)>);

/// Read every result row of a `.meas` database (LTspice's or ours).
pub fn read_db(path: impl AsRef<Path>) -> rusqlite::Result<(Vec<StepParams>, Vec<DbResult>)> {
    let c = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let mut names = std::collections::HashMap::new();
    {
        let mut q = c.prepare("SELECT Key, Name FROM Parameters")?;
        for row in q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
            let (k, n) = row?;
            names.insert(k, n);
        }
    }
    let mut steps: Vec<StepParams> = Vec::new();
    {
        let mut q = c.prepare("SELECT Step, Key, Value FROM Steps ORDER BY Step, Key")?;
        for row in q.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, f64>(2)?,
            ))
        })? {
            let (s, k, v) = row?;
            let n = names.get(&k).cloned().unwrap_or_default();
            match steps.last_mut() {
                Some((ls, p)) if *ls == s => p.push((n, v)),
                _ => steps.push((s, vec![(n, v)])),
            }
        }
    }
    let mut q = c.prepare(
        "SELECT m.ID, m.Name, m.Expression, m.Type, m.Complex, r.Step, r.Re, r.Im, r.'FROM', r.'TO', r.'AT', r.Success \
         FROM Results r JOIN Measurements m ON m.ID = r.ID ORDER BY r.Step, m.ID",
    )?;
    let rows = q
        .query_map([], |r| {
            Ok(DbResult {
                id: r.get(0)?,
                name: r.get(1)?,
                expression: r.get(2)?,
                mtype: r.get(3)?,
                complex: r.get::<_, i64>(4)? != 0,
                step: r.get(5)?,
                re: r.get(6)?,
                im: r.get(7)?,
                from: r.get(8)?,
                to: r.get(9)?,
                at: r.get(10)?,
                success: r.get::<_, i64>(11)? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok((steps, rows))
}
