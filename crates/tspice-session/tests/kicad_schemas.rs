//! The KiCad hand-off JSON contracts in `docs/integration/schemas/`:
//!
//! - `kicad-handoff-1.json` and `backanno-1.json` are written by hand (they
//!   are the contract with Cathode); our fixture bundles must satisfy the first.
//! - `kicad-import-1.json` and `kicad-link-1.json` are generated from the Rust
//!   types. Regenerate with
//!   `UPDATE_GOLDEN=1 cargo test -p tspice-session --test kicad_schemas`.

use std::path::{Path, PathBuf};

use serde_json::Value;
use tspice_session::SessionConfig;
use tspice_session::kicad::{self, ImportOptions, ImportResult, LinkFile};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn schema_dir() -> PathBuf {
    repo().join("docs/integration/schemas")
}

fn load(p: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p:?}: {e}")))
        .unwrap_or_else(|e| panic!("{p:?}: {e}"))
}

/// A small JSON Schema checker for the subset these schemas use: type,
/// const, enum, required, properties, items, oneOf, anyOf, allOf and local
/// `$ref`s. Returns the first violation.
fn check(root: &Value, s: &Value, v: &Value, at: &str) -> Result<(), String> {
    let Some(o) = s.as_object() else {
        return Ok(()); // `true` / `{}`
    };
    if let Some(r) = o.get("$ref").and_then(Value::as_str) {
        let path = r
            .strip_prefix("#/")
            .ok_or(format!("{at}: remote $ref {r}"))?;
        let mut t = root;
        for seg in path.split('/') {
            t = &t[seg];
        }
        check(root, t, v, at)?;
    }
    if let Some(c) = o.get("const")
        && c != v
    {
        return Err(format!("{at}: {v} is not {c}"));
    }
    if let Some(e) = o.get("enum").and_then(Value::as_array)
        && !e.contains(v)
    {
        return Err(format!("{at}: {v} not in {e:?}"));
    }
    if let Some(t) = o.get("type") {
        let types: Vec<&str> = match t {
            Value::String(s) => vec![s.as_str()],
            Value::Array(a) => a.iter().filter_map(Value::as_str).collect(),
            _ => vec![],
        };
        let ok = types.iter().any(|t| match *t {
            "object" => v.is_object(),
            "array" => v.is_array(),
            "string" => v.is_string(),
            "boolean" => v.is_boolean(),
            "number" => v.is_number(),
            "integer" => v.is_i64() || v.is_u64(),
            "null" => v.is_null(),
            _ => false,
        });
        if !ok {
            return Err(format!("{at}: {v} is not {types:?}"));
        }
    }
    if let Some(req) = o.get("required").and_then(Value::as_array)
        && let Some(obj) = v.as_object()
    {
        for k in req.iter().filter_map(Value::as_str) {
            if !obj.contains_key(k) {
                return Err(format!("{at}: missing required `{k}`"));
            }
        }
    }
    if let Some(props) = o.get("properties").and_then(Value::as_object)
        && let Some(obj) = v.as_object()
    {
        for (k, ps) in props {
            if let Some(x) = obj.get(k) {
                check(root, ps, x, &format!("{at}.{k}"))?;
            }
        }
    }
    if let Some(items) = o.get("items")
        && let Some(arr) = v.as_array()
    {
        for (i, x) in arr.iter().enumerate() {
            check(root, items, x, &format!("{at}[{i}]"))?;
        }
    }
    if let Some(all) = o.get("allOf").and_then(Value::as_array) {
        for s in all {
            check(root, s, v, at)?;
        }
    }
    if let Some(any) = o.get("anyOf").and_then(Value::as_array)
        && !any.iter().any(|s| check(root, s, v, at).is_ok())
    {
        return Err(format!("{at}: matches none of anyOf"));
    }
    if let Some(one) = o.get("oneOf").and_then(Value::as_array) {
        let n = one.iter().filter(|s| check(root, s, v, at).is_ok()).count();
        if n != 1 {
            return Err(format!("{at}: matches {n} of oneOf"));
        }
    }
    Ok(())
}

fn validate(schema: &Value, v: &Value) -> Result<(), String> {
    check(schema, schema, v, "$")
}

fn fixtures() -> Vec<PathBuf> {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/kicad");
    let mut out = Vec::new();
    for sub in ["ldo", "amp"] {
        for e in std::fs::read_dir(d.join(sub)).unwrap().flatten() {
            if e.path().extension().is_some_and(|x| x == "json") {
                out.push(e.path());
            }
        }
    }
    out.sort();
    out
}

#[test]
fn fixture_bundles_match_the_handoff_schema() {
    let schema = load(&schema_dir().join("kicad-handoff-1.json"));
    let fx = fixtures();
    assert!(fx.len() >= 4);
    for f in &fx {
        let v = load(f);
        validate(&schema, &v).unwrap_or_else(|e| panic!("{f:?}: {e}"));
        // and the reader accepts them
        kicad::parse_bundle(&v.to_string()).unwrap();
    }
    // the checker does catch problems
    let mut bad = load(&fx[0]);
    bad["parts"][0]["status"] = "weird".into();
    assert!(validate(&schema, &bad).is_err());
    let mut both = load(&fx[0]);
    both["spice"]["text"] = "x".into();
    both["spice"]["path"] = "y".into();
    assert!(validate(&schema, &both).is_err());
    let mut missing = load(&fx[0]);
    missing.as_object_mut().unwrap().remove("ports");
    assert!(validate(&schema, &missing).is_err());
}

#[test]
fn backanno_schema_is_well_formed() {
    let schema = load(&schema_dir().join("backanno-1.json"));
    let ok = serde_json::json!({
        "format": "tspice.backanno/1", "handoff_id": "x",
        "changes": [{"ref": "R3", "field": "Value", "from": "1k", "to": "820", "to_si": 820.0}]
    });
    validate(&schema, &ok).unwrap();
    let bad = serde_json::json!({"format": "tspice.backanno/1", "handoff_id": "x", "changes": [{"ref": "R3"}]});
    assert!(validate(&schema, &bad).is_err());
}

fn generated(id: &str, title: &str, description: &str, mut v: Value) -> String {
    let o = v.as_object_mut().unwrap();
    o.insert(
        "$id".into(),
        format!("https://turbospice.dev/schemas/{id}").into(),
    );
    o.insert("title".into(), title.into());
    o.insert("description".into(), description.into());
    serde_json::to_string_pretty(&v).unwrap() + "\n"
}

#[test]
fn generated_schemas_are_current() {
    let files = [
        (
            "kicad-import-1.json",
            generated(
                "kicad-import-1.json",
                "tspice.kicad-import/1",
                "Result of `tspice --json kicad import` and of the MCP tool `import_kicad` (which adds `design_id`). Generated from tspice_session::kicad::ImportResult.",
                serde_json::to_value(schemars::schema_for!(ImportResult)).unwrap(),
            ),
        ),
        (
            "kicad-link-1.json",
            generated(
                "kicad-link-1.json",
                "tspice.kicad-link/1",
                "testbench.tspice-link.json, written beside the testbench on every import. Generated from tspice_session::kicad::LinkFile.",
                serde_json::to_value(schemars::schema_for!(LinkFile)).unwrap(),
            ),
        ),
    ];
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    for (name, text) in files {
        let p = schema_dir().join(name);
        if update {
            std::fs::write(&p, &text).unwrap();
            continue;
        }
        let have = std::fs::read_to_string(&p).unwrap_or_default();
        assert!(
            have == text,
            "{name} is out of date; run UPDATE_GOLDEN=1 cargo test -p tspice-session --test kicad_schemas"
        );
    }
}

#[test]
fn import_outputs_match_their_schemas() {
    let import_schema = load(&schema_dir().join("kicad-import-1.json"));
    let link_schema = load(&schema_dir().join("kicad-link-1.json"));
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/kicad/ldo");
    let d = std::env::temp_dir().join(format!("tspice-kicad-schema-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for f in ["design.json", "kicad.cir"] {
        std::fs::copy(src.join(f), d.join(f)).unwrap();
    }
    let r = kicad::import(
        &d.join("design.json"),
        &ImportOptions::default(),
        &SessionConfig::builtin_only(),
    )
    .unwrap();
    let v = serde_json::to_value(&r).unwrap();
    validate(&import_schema, &v).unwrap();
    validate(&link_schema, &load(&r.link)).unwrap();
    let _ = std::fs::remove_dir_all(&d);
}
