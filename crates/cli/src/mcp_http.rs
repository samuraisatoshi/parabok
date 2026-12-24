// Optional Streamable HTTP transport for `parabok mcp --http <bind>`.
use std::collections::HashMap;
use std::io::Write;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use parabok_domain::{INVALID_INPUT, NETWORK_FAILURE, Result, coded};
use serde_json::{Value, json};

use crate::args::Format;
use crate::mcp::{self, SessionState};
use crate::mcp_http_wire::{
    HttpRequest, authorized, is_allowed_origin, read_request, write_empty, write_json,
};
use crate::mcp_resources::Watch;
use crate::mcp_roots::Roots;

const SSE_PING_INTERVAL: Duration = Duration::from_secs(15);

pub struct HttpOptions {
    pub bind: String,
    pub bearer_env: Option<String>,
    pub allow_remote: bool,
    pub format: Format,
}

struct Session {
    id: String,
    watch: Arc<Watch>,
    roots: Arc<Roots>,
    state: Mutex<SessionState>,
    sse: Mutex<Vec<Sender<Value>>>,
}

impl Session {
    fn new(id: String) -> Arc<Self> {
        let session = Arc::new(Self {
            id,
            watch: Arc::new(Watch::default()),
            roots: Arc::new(Roots::default()),
            state: Mutex::new(SessionState::default()),
            sse: Mutex::new(Vec::new()),
        });
        let notify_target = Arc::clone(&session);
        crate::mcp_resources::watch(
            Arc::clone(&session.watch),
            Arc::clone(&session.roots),
            Arc::new(move |msg| notify_target.broadcast(msg)),
        );
        session
    }

    fn broadcast(&self, msg: &Value) {
        let mut senders = self.sse.lock().unwrap_or_else(|p| p.into_inner());
        senders.retain(|tx| tx.send(msg.clone()).is_ok());
    }

    fn close(&self) {
        self.watch.close();
        let mut senders = self.sse.lock().unwrap_or_else(|p| p.into_inner());
        senders.clear();
    }
}

struct ServerState {
    sessions: Mutex<HashMap<String, Arc<Session>>>,
    next_id: AtomicU64,
    bearer: Option<String>,
}

impl ServerState {
    fn create_session(&self) -> Arc<Session> {
        let seq = self.next_id.fetch_add(1, Ordering::Relaxed);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seed = format!("{}:{}:{seq}", std::process::id(), now);
        let id = parabok_domain::Hash::blob(seed.as_bytes()).to_hex()[..32].to_string();
        let session = Session::new(id.clone());
        self.sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(id, Arc::clone(&session));
        session
    }

    fn get_session(&self, id: &str) -> Option<Arc<Session>> {
        self.sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .get(id)
            .cloned()
    }

    fn delete_session(&self, id: &str) -> bool {
        let removed = self
            .sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(id);
        if let Some(session) = removed {
            session.close();
            true
        } else {
            false
        }
    }

    fn session_count(&self) -> usize {
        self.sessions
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .len()
    }
}

pub fn listen(opts: HttpOptions) -> Result<()> {
    let bearer = match opts.bearer_env.as_deref() {
        Some(var) => {
            let token = std::env::var(var).map_err(|_| {
                coded(
                    &INVALID_INPUT,
                    "bearer token environment variable is not set",
                )
                .ctx("env", var)
            })?;
            if token.trim().is_empty() {
                return Err(
                    coded(&INVALID_INPUT, "bearer token environment variable is empty")
                        .ctx("env", var),
                );
            }
            Some(token)
        }
        None => None,
    };

    let listener = TcpListener::bind(&opts.bind)
        .map_err(|err| coded(&NETWORK_FAILURE, err.to_string()).ctx("bind", &opts.bind))?;
    let addr = listener
        .local_addr()
        .map_err(|err| coded(&NETWORK_FAILURE, err.to_string()).ctx("op", "local_addr"))?;
    if !addr.ip().is_loopback() && (!opts.allow_remote || bearer.is_none()) {
        return Err(coded(
            &INVALID_INPUT,
            "non-loopback MCP HTTP bind requires both --allow-remote and --bearer-env",
        )
        .ctx("bind", addr.to_string()));
    }

    let endpoint = format!("http://{addr}/mcp");
    crate::present::emit(
        opts.format,
        json!({
            "listening": addr.to_string(),
            "transport": "http",
            "endpoint": endpoint,
        }),
        format!("listening on {endpoint}"),
    );
    let _ = std::io::stdout().flush();

    let state = Arc::new(ServerState {
        sessions: Mutex::new(HashMap::new()),
        next_id: AtomicU64::new(1),
        bearer,
    });
    for incoming in listener.incoming() {
        let Ok(stream) = incoming else {
            continue;
        };
        let state = Arc::clone(&state);
        std::thread::spawn(move || handle_connection(stream, state));
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream, state: Arc<ServerState>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let req = match read_request(&mut stream) {
        Ok(Some(req)) => req,
        Ok(None) => return,
        Err((status, msg)) => {
            let _ = write_json(&mut stream, status, None, &json!({"error": msg}));
            return;
        }
    };
    if let Some(origin) = req.headers.get("origin")
        && !is_allowed_origin(origin)
    {
        let _ = write_json(
            &mut stream,
            403,
            None,
            &json!({"error": "forbidden origin"}),
        );
        return;
    }
    if req.path == "/healthz" && req.method == "GET" {
        let body = json!({
            "ok": true,
            "name": "parabok",
            "version": env!("CARGO_PKG_VERSION"),
            "transport": "http",
            "sessions": state.session_count(),
        });
        let _ = write_json(&mut stream, 200, None, &body);
        return;
    }
    if req.path != "/mcp" {
        let _ = write_json(&mut stream, 404, None, &json!({"error": "not found"}));
        return;
    }
    if !authorized(&req, state.bearer.as_deref()) {
        let _ = write_json(&mut stream, 401, None, &json!({"error": "unauthorized"}));
        return;
    }
    match req.method.as_str() {
        "POST" => handle_post(&mut stream, &req, &state),
        "GET" => handle_sse(stream, &req, &state),
        "DELETE" => handle_delete(&mut stream, &req, &state),
        _ => {
            let _ = write_json(
                &mut stream,
                405,
                None,
                &json!({"error": "method not allowed"}),
            );
        }
    }
}

fn handle_post(stream: &mut TcpStream, req: &HttpRequest, state: &ServerState) {
    let payload: Value = match serde_json::from_slice(&req.body) {
        Ok(val) => val,
        Err(err) => {
            let body = json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": {"code": -32700, "message": err.to_string()}
            });
            let _ = write_json(stream, 400, None, &body);
            return;
        }
    };
    let session = match req.headers.get("mcp-session-id") {
        Some(sid) => match state.get_session(sid) {
            Some(found) => Some(found),
            None => {
                let _ = write_json(stream, 404, None, &json!({"error": "session not found"}));
                return;
            }
        },
        None => {
            let is_init = payload.get("method").and_then(Value::as_str) == Some("initialize");
            is_init.then(|| state.create_session())
        }
    };
    let sid = session.as_ref().map(|s| s.id.as_str());
    let response = match &session {
        Some(sess) => dispatch_in_session(payload, sess),
        None => {
            let watch = Watch::default();
            let roots = Roots::default();
            let mut local = SessionState::default();
            let noop: crate::mcp_resources::Notify = Arc::new(|_| {});
            dispatch_value(payload, &watch, &roots, &mut local, &noop)
        }
    };
    match response {
        Some(value) => {
            let _ = write_json(stream, 200, sid, &value);
        }
        None => {
            let _ = write_empty(stream, 202, sid);
        }
    }
}

fn dispatch_in_session(payload: Value, session: &Arc<Session>) -> Option<Value> {
    let mut guard = session.state.lock().unwrap_or_else(|p| p.into_inner());
    let target = Arc::clone(session);
    let notify: crate::mcp_resources::Notify = Arc::new(move |msg| target.broadcast(msg));
    dispatch_value(payload, &session.watch, &session.roots, &mut guard, &notify)
}

fn dispatch_value(
    payload: Value,
    watch: &Watch,
    roots: &Roots,
    state: &mut SessionState,
    notify: &crate::mcp_resources::Notify,
) -> Option<Value> {
    match payload {
        Value::Array(items) => {
            let replies: Vec<Value> = items
                .into_iter()
                .filter_map(|msg| mcp::handle_rpc(msg, watch, roots, state, notify))
                .collect();
            (!replies.is_empty()).then_some(Value::Array(replies))
        }
        single => mcp::handle_rpc(single, watch, roots, state, notify),
    }
}

fn handle_sse(mut stream: TcpStream, req: &HttpRequest, state: &ServerState) {
    let Some(sid) = req.headers.get("mcp-session-id") else {
        let _ = write_json(
            &mut stream,
            400,
            None,
            &json!({"error": "missing Mcp-Session-Id"}),
        );
        return;
    };
    let Some(session) = state.get_session(sid) else {
        let _ = write_json(
            &mut stream,
            404,
            None,
            &json!({"error": "session not found"}),
        );
        return;
    };
    let (tx, rx) = mpsc::channel();
    session
        .sse
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push(tx);
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\nMcp-Session-Id: {}\r\n\r\n",
        session.id
    );
    if stream.write_all(head.as_bytes()).is_err() || stream.flush().is_err() {
        return;
    }
    loop {
        match rx.recv_timeout(SSE_PING_INTERVAL) {
            Ok(msg) => {
                let frame = format!("event: message\ndata: {msg}\n\n");
                if stream.write_all(frame.as_bytes()).is_err() || stream.flush().is_err() {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if session.watch.is_closed()
                    || stream.write_all(b": ping\n\n").is_err()
                    || stream.flush().is_err()
                {
                    break;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}

fn handle_delete(stream: &mut TcpStream, req: &HttpRequest, state: &ServerState) {
    let Some(sid) = req.headers.get("mcp-session-id") else {
        let _ = write_json(
            stream,
            400,
            None,
            &json!({"error": "missing Mcp-Session-Id"}),
        );
        return;
    };
    if state.delete_session(sid) {
        let _ = write_empty(stream, 204, None);
    } else {
        let _ = write_json(stream, 404, None, &json!({"error": "session not found"}));
    }
}
