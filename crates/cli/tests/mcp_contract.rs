// What an agent can rely on from `parabok mcp`.
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

struct Client {
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    child: std::process::Child,
    next: i64,
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Client {
    fn spawn() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_parabok"))
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        Self {
            stdin: child.stdin.take().unwrap(),
            stdout: BufReader::new(child.stdout.take().unwrap()),
            child,
            next: 0,
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let body = json!({"jsonrpc": "2.0", "id": self.next, "method": method, "params": params});
        writeln!(self.stdin, "{body}").unwrap();
        self.stdin.flush().unwrap();
        let mut line = String::new();
        assert!(
            self.stdout.read_line(&mut line).unwrap() > 0,
            "mcp closed stdout"
        );
        serde_json::from_str(line.trim()).unwrap()
    }

    fn call(&mut self, name: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name": name, "arguments": arguments}))
    }

    fn tools(&mut self) -> Vec<Value> {
        let listed = self.request("tools/list", json!({}));
        listed["result"]["tools"].as_array().unwrap().clone()
    }
}

fn lab(name: &str) -> (PathBuf, PathBuf) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    let work = root.join("work");
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("a.txt"), "seed").unwrap();
    (root.join("repo"), work)
}

fn ok(reply: &Value) -> &Value {
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    &reply["result"]
}

fn refused(reply: &Value, field: &str) {
    let data = &reply["error"]["data"];
    assert_eq!(data["code"], "invalid_arguments", "{reply}");
    assert_eq!(data["context"]["field"], field, "{reply}");
}

/// A campaign with one seeded hypothesis, built only through the tools.
fn seeded(client: &mut Client, name: &str) -> (PathBuf, String) {
    let (repo, work) = lab(name);
    ok(&client.call("init", json!({"repo": repo})));
    ok(&client.call(
        "campaign_create",
        json!({"repo": repo, "name": "engine", "metrics": ["speed:higher"]}),
    ));
    let seed = client.call(
        "seed",
        json!({"repo": repo, "path": work, "premise": "the engine is slow", "campaign": "engine"}),
    );
    let variant = ok(&seed)["structuredContent"]["variant"]
        .as_str()
        .unwrap_or_else(|| panic!("{seed}"))
        .to_string();
    (repo, variant)
}

#[test]
fn only_the_agent_commands_are_listed_and_cli_only_ones_are_refused() {
    let mut client = Client::spawn();
    let names: Vec<String> = client
        .tools()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect();
    for hidden in ["tui", "web", "serve", "obsidian", "mcp", "setup"] {
        assert!(
            !names.iter().any(|name| name == hidden),
            "{hidden} is listed"
        );
        let reply = client.call(hidden, json!({}));
        assert_eq!(reply["result"]["isError"], true, "{reply}");
        let body: Value =
            serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(body["code"], "unknown_tool", "{body}");
        assert_eq!(body["context"]["reason"], "cli_only", "{body}");
    }
}

#[test]
fn a_cli_only_command_refuses_to_start_under_the_mcp_environment() {
    let out = Command::new(env!("CARGO_BIN_EXE_parabok"))
        .arg(if cfg!(feature = "tui") {
            "tui"
        } else {
            "serve"
        })
        .env("PARABOK_MCP", "1")
        .output()
        .unwrap();
    assert!(!out.status.success());
    let body: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(body["code"], "unknown_tool", "{body}");
    assert_eq!(body["context"]["reason"], "cli_only", "{body}");
}

#[test]
fn every_tool_and_field_is_described_and_every_schema_is_closed() {
    let mut client = Client::spawn();
    for tool in client.tools() {
        let name = tool["name"].as_str().unwrap();
        assert!(
            tool["description"].as_str().is_some_and(|d| d.len() > 40),
            "{name}"
        );
        let input = &tool["inputSchema"];
        assert_eq!(input["type"], "object", "{name}");
        assert_eq!(input["additionalProperties"], false, "{name}");
        for (field, spec) in input["properties"].as_object().unwrap() {
            assert!(
                spec["description"]
                    .as_str()
                    .is_some_and(|d| !d.trim().is_empty()),
                "{name}.{field} has no description"
            );
        }
        for hint in [
            "readOnlyHint",
            "destructiveHint",
            "idempotentHint",
            "openWorldHint",
        ] {
            assert!(
                tool["annotations"][hint].is_boolean(),
                "{name} lacks {hint}"
            );
        }
    }
}

#[test]
fn read_tools_are_read_only_and_write_tools_are_not() {
    let mut client = Client::spawn();
    let tools = client.tools();
    let hint = |name: &str, key: &str| {
        tools.iter().find(|tool| tool["name"] == name).unwrap()["annotations"][key].clone()
    };
    for read in [
        "context",
        "frontier",
        "why",
        "recall",
        "compare",
        "campaign_list",
        "status",
    ] {
        assert_eq!(hint(read, "readOnlyHint"), true, "{read}");
    }
    for write in [
        "record",
        "score",
        "reject",
        "seed",
        "campaign_create",
        "promote",
    ] {
        assert_eq!(hint(write, "readOnlyHint"), false, "{write}");
    }
    for remote in ["push", "fetch"] {
        assert_eq!(hint(remote, "openWorldHint"), true, "{remote}");
    }
    assert_eq!(hint("promote", "destructiveHint"), true);
    assert_eq!(hint("reject", "destructiveHint"), true);
    assert_eq!(hint("score", "idempotentHint"), true);
    let score = tools.iter().find(|tool| tool["name"] == "score").unwrap();
    assert!(score["description"].as_str().unwrap().contains("`key`"));
    assert_eq!(hint("frontier", "openWorldHint"), false);
}

/// The part of JSON Schema the output schemas use: type, enum, const, required, properties, items, anyOf.
fn violations(schema: &Value, value: &Value, at: &str) -> Vec<String> {
    let mut found = Vec::new();
    if let Some(options) = schema["anyOf"].as_array() {
        if options
            .iter()
            .all(|option| !violations(option, value, at).is_empty())
        {
            found.push(format!("{at}: matches none of anyOf"));
        }
        return found;
    }
    let kinds: Vec<&str> = match &schema["type"] {
        Value::String(kind) => vec![kind.as_str()],
        Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    let fits = |kind: &&str| match *kind {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "boolean" => value.is_boolean(),
        "integer" => value.is_i64() || value.is_u64(),
        "number" => value.is_number(),
        "null" => value.is_null(),
        other => panic!("{at}: the test does not know type {other}"),
    };
    if !kinds.is_empty() && !kinds.iter().any(fits) {
        found.push(format!("{at}: not {kinds:?}: {value}"));
        return found;
    }
    if let Some(choices) = schema["enum"].as_array()
        && !choices.contains(value)
    {
        found.push(format!("{at}: {value} is not one of {choices:?}"));
    }
    if let Some(only) = schema.get("const")
        && only != value
    {
        found.push(format!("{at}: {value} is not {only}"));
    }
    if let Some(object) = value.as_object() {
        for key in schema["required"].as_array().into_iter().flatten() {
            let key = key.as_str().unwrap();
            if !object.contains_key(key) {
                found.push(format!("{at}: lacks {key}"));
            }
        }
        for (key, inner) in schema["properties"].as_object().into_iter().flatten() {
            if let Some(child) = object.get(key) {
                found.extend(violations(inner, child, &format!("{at}.{key}")));
            }
        }
        if let Some(each) = schema.get("additionalProperties").filter(|v| v.is_object()) {
            for (key, child) in object {
                found.extend(violations(each, child, &format!("{at}.{key}")));
            }
        }
    }
    if let (Some(items), Some(each)) = (value.as_array(), schema.get("items")) {
        for (n, item) in items.iter().enumerate() {
            found.extend(violations(each, item, &format!("{at}[{n}]")));
        }
    }
    found
}

/// A campaign with two measured hypotheses, so every read tool has something to say.
fn measured(client: &mut Client, name: &str) -> (PathBuf, String, String) {
    let (repo, first) = seeded(client, name);
    let work = repo.parent().unwrap().join("work");
    std::fs::write(work.join("a.txt"), "changed").unwrap();
    let recorded = client.call(
        "record",
        json!({"repo": repo, "workspace": work, "premise": "a change is faster"}),
    );
    let second = ok(&recorded)["structuredContent"]["variant"]
        .as_str()
        .unwrap()
        .to_string();
    for (variant, key, value) in [(&first, "k1", "1"), (&second, "k2", "2")] {
        ok(&client.call(
            "score",
            json!({"repo": repo, "variant": variant, "key": key, "metrics": [format!("speed={value}")]}),
        ));
    }
    ok(&client.call(
        "spend",
        json!({"repo": repo, "tokens": 120, "campaign": "engine"}),
    ));
    (repo, first, second)
}

#[test]
fn read_tools_publish_an_output_schema_that_the_result_satisfies() {
    let mut client = Client::spawn();
    let (repo, first, second) = measured(&mut client, "mcp-contract-output");
    let tools = client.tools();
    let work = repo.parent().unwrap().join("work");
    let calls = [
        ("campaign_list", json!({"repo": repo})),
        ("frontier", json!({"repo": repo})),
        ("context", json!({"repo": repo})),
        ("context", json!({"repo": repo, "view": "tree"})),
        ("context", json!({"repo": repo, "view": "full"})),
        ("why", json!({"repo": repo, "variant": first})),
        ("why", json!({"repo": repo, "variants": [first, second]})),
        ("recall", json!({"repo": repo, "query": "faster"})),
        (
            "compare",
            json!({"repo": repo, "left": first, "right": second}),
        ),
        ("status", json!({"repo": repo, "workspace": work})),
        (
            "file_diff",
            json!({"repo": repo, "left": first, "right": second, "path": "a.txt"}),
        ),
        ("guide", json!({"repo": repo})),
        ("capabilities", json!({})),
        ("doctor", json!({"repo": repo})),
        ("export", json!({"repo": repo})),
        ("assistant", json!({"part": "objetivo"})),
        (
            "spend",
            json!({"repo": repo, "tokens": 5, "campaign": "engine"}),
        ),
    ];
    for tool in &tools {
        if tool["annotations"]["readOnlyHint"] == true {
            assert_eq!(
                tool["outputSchema"]["type"], "object",
                "{} lacks outputSchema",
                tool["name"]
            );
        }
    }
    for (name, arguments) in calls {
        let schema = &tools.iter().find(|tool| tool["name"] == name).unwrap()["outputSchema"];
        assert_eq!(
            schema["type"], "object",
            "{name} has no object output schema"
        );
        let reply = client.call(name, arguments.clone());
        let structured = &ok(&reply)["structuredContent"];
        let text: Value =
            serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(
            &text, structured,
            "{name}: text and structured content differ"
        );
        let broken = violations(schema, structured, name);
        assert!(
            broken.is_empty(),
            "{name} {arguments}: {broken:#?}\n{structured}"
        );
    }
}

#[test]
fn every_successful_call_carries_structured_content_equal_to_its_text() {
    let mut client = Client::spawn();
    let (repo, first, _) = measured(&mut client, "mcp-contract-equal");
    let calls = [
        (
            "status",
            json!({"repo": repo, "workspace": repo.parent().unwrap().join("work")}),
        ),
        ("guide", json!({"repo": repo})),
        (
            "reject",
            json!({"repo": repo, "variant": first, "reason": "slower than the change"}),
        ),
        (
            "score",
            json!({"repo": repo, "variant": first, "key": "k9", "metrics": ["speed=1"]}),
        ),
    ];
    for (name, arguments) in calls {
        let reply = client.call(name, arguments);
        let structured = &ok(&reply)["structuredContent"];
        let text: Value =
            serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(&text, structured, "{name}");
    }
}

#[test]
fn an_array_result_is_wrapped_so_structured_content_is_an_object() {
    let mut client = Client::spawn();
    let (repo, variant) = seeded(&mut client, "mcp-contract-wrap");
    let reply = client.call(
        "why",
        json!({"repo": repo, "variants": [variant.clone(), variant]}),
    );
    let structured = &ok(&reply)["structuredContent"];
    assert_eq!(structured["items"].as_array().unwrap().len(), 2, "{reply}");
}

#[test]
fn an_unknown_field_is_refused_and_names_the_valid_ones() {
    let mut client = Client::spawn();
    let reply = client.call("frontier", json!({"campain": "engine"}));
    refused(&reply, "campain");
    let valid = reply["error"]["data"]["context"]["valid"].as_str().unwrap();
    assert!(valid.contains("campaign"), "{valid}");
}

#[test]
fn a_wrong_type_or_value_is_refused_naming_the_field() {
    let mut client = Client::spawn();
    refused(&client.call("context", json!({"view": "brief"})), "view");
    refused(&client.call("context", json!({"limit": "many"})), "limit");
    refused(&client.call("context", json!({"limit": -1})), "limit");
    refused(&client.call("frontier", json!({"campaign": 7})), "campaign");
    refused(
        &client.call("why", json!({"variant": "not-hex!"})),
        "variant",
    );
    refused(
        &client.call("why", json!({"variants": "abcdef12"})),
        "variants",
    );
    refused(&client.call("score", json!({"variant": "abcdef12"})), "key");
    refused(
        &client.call(
            "fetch",
            json!({"from": "127.0.0.1:9419", "variant": "abcdef12"}),
        ),
        "variant",
    );
    refused(
        &client.call("campaign_create", json!({"name": "x"})),
        "metrics",
    );
}

#[test]
fn a_whole_number_may_arrive_as_digits() {
    let mut client = Client::spawn();
    let (repo, _) = seeded(&mut client, "mcp-contract-digits");
    ok(&client.call("context", json!({"repo": repo, "limit": "3"})));
    ok(&client.call("context", json!({"repo": repo, "limit": 3})));
}

#[test]
fn a_refusal_never_carries_command_line_parser_text() {
    let mut client = Client::spawn();
    let replies = [
        client.call("frontier", json!({"campain": "x"})),
        client.call("context", json!({"view": "nope"})),
        client.call("score", json!({})),
    ];
    for reply in replies {
        let text = reply.to_string();
        for parser in ["unexpected argument", "Usage:", "--help", "error: "] {
            assert!(!text.contains(parser), "{parser} in {text}");
        }
    }
}

#[test]
fn a_failed_call_has_no_structured_content() {
    let mut client = Client::spawn();
    let (repo, _) = seeded(&mut client, "mcp-contract-failed");
    let reply = client.call("frontier", json!({"repo": repo, "campaign": "nope"}));
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    assert!(
        reply["result"].get("structuredContent").is_none(),
        "{reply}"
    );
}

#[test]
fn the_validator_of_these_tests_rejects_what_it_should() {
    let schema = json!({"type": "object", "required": ["a"], "properties": {
        "a": {"type": "integer"}, "b": {"type": "string", "enum": ["x"]},
        "c": {"type": "array", "items": {"type": "string"}}}});
    assert!(violations(&schema, &json!({"a": 1, "b": "x", "c": ["s"]}), "t").is_empty());
    for bad in [
        json!({}),
        json!({"a": "1"}),
        json!({"a": 1, "b": "y"}),
        json!({"a": 1, "c": [1]}),
    ] {
        assert!(!violations(&schema, &bad, "t").is_empty(), "{bad}");
    }
    let either = json!({"anyOf": [{"type": "string"}, {"type": "integer"}]});
    assert!(violations(&either, &json!(true), "t").len() == 1);
}
