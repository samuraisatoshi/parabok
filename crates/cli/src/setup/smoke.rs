// Starts the configured command and asks what a runner would ask: obsidian-vault/12-Scope-Docs/CD-PRBK-21-setup-por-runner.md
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use parabok_domain::{IO_FAILURE, PROTOCOL_VIOLATION, Result, coded};
use serde_json::{Value, json};

const WAIT: Duration = Duration::from_secs(15);

/// Handshake, list the tools, read the research-loop prompt. Returns the number of tools.
pub fn check(program: &str, args: &[String], dir: &Path) -> Result<usize> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| {
            coded(&IO_FAILURE, err.to_string())
                .ctx("op", "start the configured command")
                .ctx("command", program)
                .ctx(
                    "fix",
                    "put parabok on PATH, or pass --command with its full path",
                )
        })?;
    let result = talk(&mut child, program);
    let _ = child.kill();
    let _ = child.wait();
    result
}

fn talk(child: &mut Child, program: &str) -> Result<usize> {
    let mut stdin = child.stdin.take().expect("piped");
    let stdout = child.stdout.take().expect("piped");
    let (send, lines) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(|line| line.ok()) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    let mut ask = |id: u32, method: &str, params: Value| -> Result<Value> {
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(stdin, "{request}")
            .and_then(|_| stdin.flush())
            .map_err(|err| refusal(program, method, &err.to_string()))?;
        let line = lines
            .recv_timeout(WAIT)
            .map_err(|_| refusal(program, method, "no answer in time"))?;
        let answer: Value = serde_json::from_str(&line)
            .map_err(|err| refusal(program, method, &format!("the answer is not JSON: {err}")))?;
        if answer.get("error").is_some() || answer["id"] != json!(id) {
            return Err(refusal(program, method, &answer.to_string()));
        }
        Ok(answer["result"].clone())
    };
    ask(
        1,
        "initialize",
        json!({"protocolVersion": "2024-11-05", "capabilities": {}}),
    )?;
    let tools = ask(2, "tools/list", json!({}))?;
    let count = tools["tools"].as_array().map_or(0, Vec::len);
    if count == 0 {
        return Err(refusal(program, "tools/list", "the server lists no tool"));
    }
    ask(3, "prompts/get", json!({"name": "research_loop"}))?;
    Ok(count)
}

fn refusal(program: &str, method: &str, detail: &str) -> parabok_domain::Error {
    coded(
        &PROTOCOL_VIOLATION,
        "the configured command does not answer as an MCP server",
    )
    .ctx("command", program)
    .ctx("method", method)
    .ctx("detail", detail)
}
