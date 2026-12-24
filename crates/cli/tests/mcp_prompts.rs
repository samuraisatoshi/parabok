// The research loop is an MCP prompt built from the assistant contract: obsidian-vault/12-Scope-Docs/CD-PRBK-20-prompt-do-ciclo.md
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

/// Runs one MCP session with a fixed locale and returns one answer per request.
fn session(lang: &str, requests: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg("mcp")
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", lang)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut answers = Vec::new();
    for (id, request) in requests.iter().enumerate() {
        let mut request = request.clone();
        request["jsonrpc"] = json!("2.0");
        request["id"] = json!(id + 1);
        writeln!(stdin, "{request}").unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        answers.push(serde_json::from_str(line.trim()).unwrap());
    }
    let _ = child.kill();
    let _ = child.wait();
    answers
}

fn get(arguments: Value) -> Value {
    json!({"method": "prompts/get", "params": {"name": "research_loop", "arguments": arguments}})
}

fn contract_part(lang: &str, part: &str) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .args(["assistant", "--part", part])
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env("LANG", lang)
        .output()
        .unwrap();
    let body: Value = serde_json::from_slice(&out.stdout).unwrap();
    body["documents"][0]["text"].as_str().unwrap().to_string()
}

fn text_of(answer: &Value) -> &str {
    answer["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{answer}"))
}

#[test]
fn the_server_advertises_prompts_and_lists_the_research_loop() {
    let answers = session(
        "en_US.UTF-8",
        &[
            json!({"method": "initialize", "params": {"protocolVersion": "2024-11-05"}}),
            json!({"method": "prompts/list", "params": {}}),
        ],
    );
    assert!(answers[0]["result"]["capabilities"]["prompts"].is_object());
    let prompts = answers[1]["result"]["prompts"].as_array().unwrap();
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    assert_eq!(prompts[0]["name"], "research_loop");
    assert!(
        prompts[0]["description"]
            .as_str()
            .is_some_and(|d| d.len() > 40)
    );
    let argument = &prompts[0]["arguments"][0];
    assert_eq!(argument["name"], "campaign");
    assert_eq!(argument["required"], false);
    assert!(
        argument["description"]
            .as_str()
            .is_some_and(|d| !d.is_empty())
    );
}

#[test]
fn the_prompt_names_the_campaign_and_carries_the_assistant_contract() {
    let answers = session(
        "en_US.UTF-8",
        &[get(json!({"campaign": "engine"})), get(json!({}))],
    );
    let named = text_of(&answers[0]);
    assert!(named.contains("campaign engine"), "{named}");
    assert_eq!(answers[0]["result"]["messages"][0]["role"], "user");
    for part in ["como-usar", "boas-praticas"] {
        assert!(
            named.contains(contract_part("en_US.UTF-8", part).trim_end()),
            "{part} is not carried"
        );
    }
    let unnamed = text_of(&answers[1]);
    assert!(!unnamed.contains("engine"));
    assert!(unnamed.contains("this repository"), "{unnamed}");
}

#[test]
fn the_prompt_follows_the_language_of_the_computer() {
    let answers = session("pt_BR.UTF-8", &[get(json!({"campaign": "engine"}))]);
    let text = text_of(&answers[0]);
    assert!(text.contains("Trabalhe na campanha Parabok engine"), "{text}");
    assert!(text.contains(contract_part("pt_BR.UTF-8", "como-usar").trim_end()));
}

#[test]
fn a_bad_prompt_or_argument_is_refused_with_a_code() {
    let answers = session(
        "en_US.UTF-8",
        &[
            json!({"method": "prompts/get", "params": {"name": "nope"}}),
            json!({"method": "prompts/get", "params": {}}),
            get(json!({"campaign": "a b"})),
            get(json!({"campaign": 3})),
            get(json!({"other": "x"})),
        ],
    );
    let code = |n: usize| {
        answers[n]["error"]["data"]["code"]
            .as_str()
            .unwrap_or("none")
    };
    assert_eq!(code(0), "unknown_prompt", "{}", answers[0]);
    assert_eq!(answers[0]["error"]["code"], -32602);
    assert_eq!(code(1), "invalid_arguments");
    for n in [2, 3, 4] {
        assert_eq!(code(n), "invalid_arguments", "{}", answers[n]);
    }
    assert_eq!(answers[2]["error"]["data"]["context"]["field"], "campaign");
    assert_eq!(answers[4]["error"]["data"]["context"]["field"], "other");
}
