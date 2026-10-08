//! Minimal, dependency-light MCP (Model Context Protocol) server core.
//!
//! Transport: newline-delimited JSON-RPC 2.0 over any `BufRead`/`Write` pair
//! (stdio for `tspice mcp`, a local socket for attaching to the app).
//! The tool/resource surface is supplied by a [`Backend`] implementation, so
//! the protocol core knows nothing about circuits. [`backend::SessionBackend`]
//! is the turbo-spice tool surface over a `tspice-session` session, and
//! [`rpc`] serves the same operations as a JSON-RPC daemon on a socket.

pub mod backend;
pub mod discovery;
pub mod live;
pub mod rpc;

use std::io::{BufRead, Write};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// Older revisions we also accept from clients.
pub const SUPPORTED_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolAnnotations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(rename = "readOnlyHint", skip_serializing_if = "Option::is_none")]
    pub read_only_hint: Option<bool>,
    #[serde(rename = "destructiveHint", skip_serializing_if = "Option::is_none")]
    pub destructive_hint: Option<bool>,
    #[serde(rename = "idempotentHint", skip_serializing_if = "Option::is_none")]
    pub idempotent_hint: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ToolDef {
    pub name: String,
    pub description: String,
    #[serde(rename = "inputSchema")]
    pub input_schema: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub annotations: Option<ToolAnnotations>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResourceDef {
    pub uri: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "mimeType", skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

/// Content returned from a tool call.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    Text(String),
    /// Base64-encoded image data + MIME type (e.g. a rendered waveform PNG).
    Image {
        data: String,
        mime_type: String,
    },
}

impl Content {
    fn to_json(&self) -> Value {
        match self {
            Content::Text(t) => json!({"type": "text", "text": t}),
            Content::Image { data, mime_type } => {
                json!({"type": "image", "data": data, "mimeType": mime_type})
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToolResult {
    pub content: Vec<Content>,
    /// Machine-readable result (MCP `structuredContent`).
    pub structured: Option<Value>,
    pub is_error: bool,
}

impl ToolResult {
    /// A successful result carrying JSON both as text and as structured content.
    pub fn json(v: Value) -> Self {
        Self {
            content: vec![Content::Text(v.to_string())],
            structured: Some(v),
            is_error: false,
        }
    }
    pub fn text(t: impl Into<String>) -> Self {
        Self {
            content: vec![Content::Text(t.into())],
            structured: None,
            is_error: false,
        }
    }
    /// A tool-level error (reported to the model, not a protocol error).
    pub fn error(msg: impl Into<String>) -> Self {
        Self {
            content: vec![Content::Text(msg.into())],
            structured: None,
            is_error: true,
        }
    }
}

/// Emits notifications (progress, log, list_changed) to the client.
pub trait Notifier {
    fn notify(&self, method: &str, params: Value);
}

/// The application surface exposed over MCP.
pub trait Backend {
    fn server_name(&self) -> &str {
        "tspice"
    }
    fn server_version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }
    /// Text shown to the model on `initialize`.
    fn instructions(&self) -> Option<String> {
        None
    }
    fn tools(&self) -> Vec<ToolDef>;
    fn call_tool(&mut self, name: &str, args: Value, notifier: &dyn Notifier) -> ToolResult;
    fn resources(&self) -> Vec<ResourceDef> {
        Vec::new()
    }
    /// Returns (mime type, text) for a resource URI.
    fn read_resource(&mut self, _uri: &str) -> Option<(String, String)> {
        None
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

struct LineNotifier<'a, W: Write> {
    out: &'a std::cell::RefCell<W>,
}

impl<W: Write> Notifier for LineNotifier<'_, W> {
    fn notify(&self, method: &str, params: Value) {
        let msg = json!({"jsonrpc": "2.0", "method": method, "params": params});
        let mut out = self.out.borrow_mut();
        let _ = writeln!(out, "{msg}");
        let _ = out.flush();
    }
}

/// Handles one JSON-RPC message; returns the response (if any).
pub fn handle_message(
    backend: &mut dyn Backend,
    msg: &Value,
    notifier: &dyn Notifier,
) -> Option<Value> {
    let id = msg.get("id").cloned();
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        // A response from the client (we never send requests) or garbage.
        return id.map(|id| error_response(id, INVALID_REQUEST, "expected a request"));
    };
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let id = id?; // notifications (no id) get no response
    let result = match method {
        "initialize" => {
            let requested = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or(PROTOCOL_VERSION);
            let version = if SUPPORTED_VERSIONS.contains(&requested) {
                requested
            } else {
                PROTOCOL_VERSION
            };
            let mut r = json!({
                "protocolVersion": version,
                "capabilities": {"tools": {"listChanged": false}, "resources": {}},
                "serverInfo": {"name": backend.server_name(), "version": backend.server_version()},
            });
            if let Some(instr) = backend.instructions() {
                r["instructions"] = Value::String(instr);
            }
            Ok(r)
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": backend.tools()})),
        "tools/call" => {
            let Some(name) = params.get("name").and_then(Value::as_str) else {
                return Some(error_response(id, INVALID_PARAMS, "missing tool name"));
            };
            if !backend.tools().iter().any(|t| t.name == name) {
                return Some(error_response(
                    id,
                    INVALID_PARAMS,
                    &format!("unknown tool: {name}"),
                ));
            }
            let mut args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            // Pass request metadata (e.g. `progressToken`) through to the backend.
            if let (Some(meta), Some(obj)) = (params.get("_meta"), args.as_object_mut()) {
                obj.entry("_meta").or_insert_with(|| meta.clone());
            }
            let r = backend.call_tool(name, args, notifier);
            let mut v = json!({
                "content": r.content.iter().map(Content::to_json).collect::<Vec<_>>(),
                "isError": r.is_error,
            });
            if let Some(s) = r.structured {
                v["structuredContent"] = s;
            }
            Ok(v)
        }
        "resources/list" => Ok(json!({"resources": backend.resources()})),
        "resources/templates/list" => Ok(json!({"resourceTemplates": []})),
        "resources/read" => {
            let uri = params
                .get("uri")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            match backend.read_resource(&uri) {
                Some((mime, text)) => {
                    Ok(json!({"contents": [{"uri": uri, "mimeType": mime, "text": text}]}))
                }
                None => Err((INVALID_PARAMS, format!("resource not found: {uri}"))),
            }
        }
        "prompts/list" => Ok(json!({"prompts": []})),
        _ => Err((METHOD_NOT_FOUND, format!("method not found: {method}"))),
    };
    Some(match result {
        Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
        Err((code, m)) => error_response(id, code, &m),
    })
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// Serve MCP over a line-oriented reader/writer until EOF.
pub fn serve<R: BufRead, W: Write>(
    backend: &mut dyn Backend,
    input: R,
    output: W,
) -> Result<(), ServeError> {
    let out = std::cell::RefCell::new(output);
    let notifier = LineNotifier { out: &out };
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(Value::Array(batch)) => {
                let rs: Vec<Value> = batch
                    .iter()
                    .filter_map(|m| handle_message(backend, m, &notifier))
                    .collect();
                (!rs.is_empty()).then_some(Value::Array(rs))
            }
            Ok(msg) => handle_message(backend, &msg, &notifier),
            Err(e) => Some(error_response(
                Value::Null,
                PARSE_ERROR,
                &format!("parse error: {e}"),
            )),
        };
        if let Some(r) = response {
            let mut o = out.borrow_mut();
            writeln!(o, "{r}")?;
            o.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;
    impl Backend for Echo {
        fn tools(&self) -> Vec<ToolDef> {
            vec![ToolDef {
                name: "echo".into(),
                description: "Echo arguments".into(),
                input_schema: json!({"type": "object", "properties": {"x": {"type": "number"}}}),
                annotations: Some(ToolAnnotations {
                    title: None,
                    read_only_hint: Some(true),
                    destructive_hint: None,
                    idempotent_hint: None,
                }),
            }]
        }
        fn call_tool(&mut self, _name: &str, args: Value, n: &dyn Notifier) -> ToolResult {
            n.notify(
                "notifications/message",
                json!({"level": "info", "data": "hi"}),
            );
            ToolResult::json(args)
        }
    }

    fn run(input: &str) -> Vec<Value> {
        let mut out = Vec::new();
        serve(&mut Echo, input.as_bytes(), &mut out).unwrap();
        String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn initialize_list_call() {
        let rs = run(concat!(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"echo","arguments":{"x":1}}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":4,"method":"nope"}"#,
            "\n",
        ));
        assert_eq!(rs[0]["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(rs[1]["result"]["tools"][0]["name"], "echo");
        assert_eq!(rs[2]["method"], "notifications/message");
        assert_eq!(rs[3]["result"]["structuredContent"]["x"], 1);
        assert_eq!(rs[4]["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn unknown_tool_and_parse_error() {
        let rs = run(
            "{bad json\n{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"tools/call\",\"params\":{\"name\":\"zz\"}}\n",
        );
        assert_eq!(rs[0]["error"]["code"], PARSE_ERROR);
        assert_eq!(rs[1]["error"]["code"], INVALID_PARAMS);
    }
}
