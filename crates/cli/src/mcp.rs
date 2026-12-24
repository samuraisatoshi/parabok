use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::{Arc, Mutex};

use parabok_domain::{
    Error, ErrorCode, INTERNAL, INVALID_ARGUMENTS, INVALID_REQUEST, IO_FAILURE, Result,
    UNKNOWN_METHOD, coded,
};
use serde_json::{Value, json};

use crate::mcp_resources::{Notify, Watch};
use crate::mcp_roots::Roots;
use crate::{mcp_prompts, mcp_resources, mcp_tools};

const PARSE_ERROR: i64 = -32700;
const MAX_FRAME: usize = 8 * 1024 * 1024;
const INSTRUCTIONS: &str = "Parabok records code hypotheses, trials, and the Pareto frontier outside Git. Start with context (default view=summary, token-budgeted), prompts/get research_loop, or read parabok://contract (or parabok://contract/<part>). After editing files, call record then score with a stable idempotency key; write responses include status and next. Subscribe to parabok://campaign/<name>/frontier instead of polling.";

/// A frame the server read: a JSON value, or a frame it must answer with an error.
enum Frame {
    Message(Value),
    Bad(i64, Error),
}

#[derive(Default)]
pub(crate) struct SessionState {
    client_supports_roots: bool,
    roots_seq: u64,
    pending_roots: BTreeSet<String>,
}

pub fn serve() -> Result<()> {
    let stdin = std::io::stdin();
    let mut reader = BufReader::new(stdin.lock());
    let stdout = Arc::new(Mutex::new(std::io::stdout()));
    let subscriptions = Arc::new(Watch::default());
    let roots = Arc::new(Roots::default());
    let mut state = SessionState::default();
    let notify_out = Arc::clone(&stdout);
    let notify: Notify = Arc::new(move |message| {
        let mut out = notify_out.lock().unwrap_or_else(|p| p.into_inner());
        if let Err(err) = write_message(&mut *out, message) {
            eprintln!("parabok mcp: notification not sent: {err}");
        }
    });
    mcp_resources::watch(
        Arc::clone(&subscriptions),
        Arc::clone(&roots),
        Arc::clone(&notify),
    );
    while let Some(frame) = read_message(&mut reader)? {
        let response = match frame {
            Frame::Message(message) => {
                handle_rpc(message, &subscriptions, &roots, &mut state, &notify)
            }
            Frame::Bad(code, err) => Some(failure(Value::Null, code, &err)),
        };
        if let Some(response) = response {
            let mut out = stdout.lock().unwrap_or_else(|p| p.into_inner());
            write_message(&mut *out, &response)?;
        }
    }
    Ok(())
}

fn request_roots(state: &mut SessionState, notify: &Notify) {
    if !state.client_supports_roots {
        return;
    }
    state.roots_seq += 1;
    let id = format!("parabok-roots-{}", state.roots_seq);
    state.pending_roots.insert(id.clone());
    notify(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "roots/list",
        "params": {}
    }));
}

pub(crate) fn handle_rpc(
    message: Value,
    watch: &Watch,
    roots: &Roots,
    state: &mut SessionState,
    notify: &Notify,
) -> Option<Value> {
    let Some(object) = message.as_object() else {
        let err = coded(&INVALID_REQUEST, "request must be a JSON object");
        return Some(failure(Value::Null, rpc_code(&err), &err));
    };
    if object.get("method").is_none()
        && let Some(id_str) = object.get("id").and_then(Value::as_str)
        && state.pending_roots.remove(id_str)
    {
        if let Some(result) = object.get("result") {
            roots.update_from_value(result);
        }
        return None;
    }
    let method = object.get("method").and_then(Value::as_str);
    let id = object.get("id").filter(|id| !id.is_null()).cloned();
    if id.is_none() {
        if matches!(
            method,
            Some("notifications/initialized" | "notifications/roots/list_changed")
        ) {
            request_roots(state, notify);
        }
        return None;
    }
    let id = id.expect("checked above");
    let result = match method {
        None => Err(coded(&INVALID_REQUEST, "method is missing")),
        Some("initialize") => {
            state.client_supports_roots = message
                .pointer("/params/capabilities/roots")
                .is_some_and(Value::is_object);
            Ok(json!({
                "protocolVersion": message
                    .pointer("/params/protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or("2024-11-05"),
                "capabilities": {"tools": {}, "prompts": {}, "resources": {"subscribe": true}},
                "serverInfo": {"name": "parabok", "version": env!("CARGO_PKG_VERSION")},
                "instructions": INSTRUCTIONS
            }))
        }
        Some("ping") => Ok(json!({})),
        Some("tools/list") => Ok(mcp_tools::list_tools()),
        Some("tools/call") => call(&message),
        Some("prompts/list") => Ok(mcp_prompts::list()),
        Some("prompts/get") => prompt(&message),
        Some("resources/list") => mcp_resources::list(roots),
        Some("resources/templates/list") => Ok(mcp_resources::templates()),
        Some("resources/read") => {
            mcp_resources::uri_param(&message).and_then(|uri| mcp_resources::read(roots, uri))
        }
        Some("resources/subscribe") => mcp_resources::uri_param(&message)
            .and_then(|uri| mcp_resources::subscribe(watch, roots, uri)),
        Some("resources/unsubscribe") => {
            mcp_resources::uri_param(&message).map(|uri| mcp_resources::unsubscribe(watch, uri))
        }
        Some(method) => Err(coded(&UNKNOWN_METHOD, "method not found").ctx("method", method)),
    };
    Some(match result {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(err) => failure(id, rpc_code(&err), &err),
    })
}

fn rpc_code(err: &Error) -> i64 {
    match err.code() {
        ErrorCode::InvalidRequest => -32600,
        ErrorCode::UnknownMethod => -32601,
        ErrorCode::UnknownTool | ErrorCode::UnknownPrompt | ErrorCode::InvalidArguments => -32602,
        ErrorCode::UnknownResource => -32002,
        _ => -32603,
    }
}

fn failure(id: Value, code: i64, err: &Error) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": err.to_string(),
            "data": crate::error_body::body(err)
        }
    })
}

fn call(message: &Value) -> Result<Value> {
    let name = message
        .pointer("/params/name")
        .and_then(Value::as_str)
        .ok_or_else(|| coded(&INVALID_ARGUMENTS, "tool name is missing"))?;
    let arguments = message
        .pointer("/params/arguments")
        .cloned()
        .unwrap_or(Value::Object(serde_json::Map::new()));
    let outcome = mcp_tools::call(name, &arguments)?;
    let mut result = json!({
        "content": [{"type": "text", "text": outcome.text}],
        "isError": outcome.failed
    });
    if let (false, Some(structured)) = (outcome.failed, outcome.structured) {
        result["structuredContent"] = structured;
    }
    Ok(result)
}

fn prompt(message: &Value) -> Result<Value> {
    let name = message
        .pointer("/params/name")
        .and_then(Value::as_str)
        .ok_or_else(|| coded(&INVALID_ARGUMENTS, "prompt name is missing"))?;
    let arguments = message.pointer("/params/arguments").unwrap_or(&Value::Null);
    mcp_prompts::get(name, arguments)
}

fn read_message(reader: &mut impl BufRead) -> Result<Option<Frame>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        let read = reader
            .read_line(&mut line)
            .map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "mcp read"))?;
        if read == 0 {
            return Ok(None);
        }
        if line == "\n" || line == "\r\n" {
            if let Some(length) = length.take() {
                return read_body(reader, length).map(Some);
            }
            continue;
        }
        let trimmed = line.trim();
        if let Some(rest) = trimmed.to_ascii_lowercase().strip_prefix("content-length:") {
            length = rest.trim().parse::<usize>().ok();
            continue;
        }
        if !trimmed.is_empty() && !is_header(trimmed) {
            return Ok(Some(parse(trimmed.as_bytes())));
        }
    }
}

fn is_header(line: &str) -> bool {
    line.split_once(':').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

fn read_body(reader: &mut impl BufRead, length: usize) -> Result<Frame> {
    if length > MAX_FRAME {
        std::io::copy(&mut reader.take(length as u64), &mut std::io::sink())
            .map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "mcp skip"))?;
        let err = coded(&INVALID_REQUEST, "mcp frame exceeds 8MB").ctx("len", length);
        return Ok(Frame::Bad(rpc_code(&err), err));
    }
    let mut body = vec![0u8; length];
    reader
        .read_exact(&mut body)
        .map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "mcp body"))?;
    Ok(parse(&body))
}

fn parse(bytes: &[u8]) -> Frame {
    match serde_json::from_slice(bytes) {
        Ok(value) => Frame::Message(value),
        Err(err) => Frame::Bad(
            PARSE_ERROR,
            coded(&INVALID_REQUEST, err.to_string()).ctx("op", "mcp json"),
        ),
    }
}

fn write_message(writer: &mut impl Write, value: &Value) -> Result<()> {
    serde_json::to_vec(value)
        .map_err(|err| coded(&INTERNAL, err.to_string()).ctx("op", "mcp json"))
        .and_then(|mut body| {
            body.push(b'\n');
            writer
                .write_all(&body)
                .and_then(|_| writer.flush())
                .map_err(|err| coded(&IO_FAILURE, err.to_string()).ctx("op", "mcp write"))
        })
}
