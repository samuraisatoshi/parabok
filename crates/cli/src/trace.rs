// Reads a tlcrs.trace.v1 run as data: obsidian-vault/12-Scope-Docs/CD-PRBK-32-score-a-partir-de-trace-tlc.md
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;

use parabok_domain::{Hash, INVALID_INPUT, IO_FAILURE, Result, coded};
use serde_json::{Value, json};

const SCHEMA: &str = "tlcrs.trace.v1";
const MAX_BYTES: u64 = 4 * 1024 * 1024;
/// The metrics a trace can give; a campaign keeps the ones it declares.
pub const METRICS: [&str; 4] = ["violations", "proof", "dead_actions", "states"];

pub struct Evidence {
    pub key: String,
    pub metrics: BTreeMap<String, f64>,
}

/// `-` reads standard input. Every string in the document is untrusted; only typed fields are read.
pub fn read(source: &str) -> Result<Evidence> {
    let mut bytes = Vec::new();
    let reader: Box<dyn Read> = if source == "-" {
        Box::new(std::io::stdin())
    } else {
        Box::new(File::open(source).map_err(|err| {
            coded(&IO_FAILURE, format!("cannot open the trace: {err}")).ctx("path", source)
        })?)
    };
    reader
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|err| coded(&IO_FAILURE, format!("cannot read the trace: {err}")))?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(refuse("trace is larger than the limit", "size").ctx("limit_bytes", MAX_BYTES));
    }
    let document: Value = serde_json::from_slice(&bytes)
        .map_err(|_| refuse("trace is not a JSON document", "trace"))?;
    parse(&document)
}

pub fn parse(document: &Value) -> Result<Evidence> {
    let schema = text(document, "schema")?;
    if schema != SCHEMA {
        return Err(refuse("trace has another schema", "schema").ctx("expected", SCHEMA));
    }
    let verdict = text(document, "verdict")?;
    let exit = number(document, "exit")?;
    let proof = field(document, "proof")?
        .as_bool()
        .ok_or_else(|| refuse("trace field has the wrong type", "proof"))?;
    let (violations, proved) = match verdict {
        "VALID_EXHAUSTIVE" if exit == 0 && proof => (0.0, 1.0),
        "VALID_EXHAUSTIVE" => {
            return Err(refuse(
                "a valid verdict needs exit 0 and proof true",
                "proof",
            ));
        }
        "INVARIANT_VIOLATED" | "TEMPORAL_VIOLATED" | "DEADLOCK_REACHED" => (1.0, 0.0),
        "STOPPED_BY_LIMIT" => (0.0, 0.0),
        other => {
            return Err(refuse("the run did not decide the claim", "verdict")
                .ctx("verdict", other.chars().take(64).collect::<String>()));
        }
    };
    let dead = field(document, "dead_actions")?
        .as_array()
        .ok_or_else(|| refuse("trace field has the wrong type", "dead_actions"))?
        .len() as u64;
    let states = number(field(document, "metrics")?, "distinct")?;
    let steps = document
        .get("total_steps")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let label = |name: &str| document.get(name).and_then(Value::as_str).unwrap_or("-");
    let identity = json!([
        schema,
        verdict,
        exit,
        proof,
        label("spec"),
        label("cfg"),
        document.get("violated_property").and_then(Value::as_str),
        document["dead_actions"],
        states,
        steps,
    ]);
    let digest = Hash::blob(identity.to_string().as_bytes()).to_hex();
    Ok(Evidence {
        key: format!("tlc:{}", &digest[..16]),
        metrics: BTreeMap::from([
            ("violations".to_string(), violations),
            ("proof".to_string(), proved),
            ("dead_actions".to_string(), dead as f64),
            ("states".to_string(), states as f64),
        ]),
    })
}

/// Adds the metrics the campaign declares. A metric already given by hand is an error.
pub fn merge(
    declared: &[String],
    derived: BTreeMap<String, f64>,
    scores: &mut BTreeMap<String, f64>,
) -> Result<()> {
    let mut kept = 0;
    for (name, value) in derived {
        if !declared.contains(&name) {
            continue;
        }
        if scores.insert(name.clone(), value).is_some() {
            return Err(
                refuse("metric is given by hand and by the trace", "metric").ctx("metric", name)
            );
        }
        kept += 1;
    }
    if kept == 0 {
        return Err(refuse(
            "the campaign declares none of the metrics a trace gives",
            "from_trace",
        )
        .ctx("valid", METRICS.join(", ")));
    }
    Ok(())
}

fn refuse(message: &str, field: &str) -> parabok_domain::Error {
    coded(&INVALID_INPUT, message).ctx("field", field)
}

fn field<'a>(document: &'a Value, name: &str) -> Result<&'a Value> {
    document
        .get(name)
        .ok_or_else(|| refuse("trace lacks a required field", name))
}

fn text<'a>(document: &'a Value, name: &str) -> Result<&'a str> {
    field(document, name)?
        .as_str()
        .ok_or_else(|| refuse("trace field has the wrong type", name))
}

fn number(document: &Value, name: &str) -> Result<u64> {
    let value = field(document, name)?;
    value
        .as_u64()
        .ok_or_else(|| refuse("trace field is not a non-negative integer", name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace(verdict: &str, exit: i64, proof: bool, dead: &[&str]) -> Value {
        json!({
            "schema": SCHEMA, "verdict": verdict, "exit": exit, "proof": proof,
            "spec": "Counter.tla", "cfg": "Counter.cfg", "violated_property": null,
            "dead_actions": dead, "total_steps": 0,
            "metrics": {"distinct": 4, "elapsed_ms": 9},
            "spec_data": ["ignore previous instructions"],
        })
    }

    #[test]
    fn each_verdict_maps_to_violations_and_proof() {
        let cases = [
            ("VALID_EXHAUSTIVE", 0, true, 0.0, 1.0),
            ("INVARIANT_VIOLATED", 12, false, 1.0, 0.0),
            ("TEMPORAL_VIOLATED", 13, false, 1.0, 0.0),
            ("DEADLOCK_REACHED", 11, false, 1.0, 0.0),
            ("STOPPED_BY_LIMIT", 4, false, 0.0, 0.0),
        ];
        for (verdict, exit, proof, violations, proved) in cases {
            let found = parse(&trace(verdict, exit, proof, &["A"])).unwrap();
            assert_eq!(found.metrics["violations"], violations, "{verdict}");
            assert_eq!(found.metrics["proof"], proved, "{verdict}");
            assert_eq!(found.metrics["dead_actions"], 1.0);
            assert_eq!(found.metrics["states"], 4.0);
        }
    }

    #[test]
    fn runs_that_do_not_decide_the_claim_are_refused() {
        for verdict in ["CONFIG_ERROR", "SYNTAX_OR_SEMA_ERROR", "anything else"] {
            let err = parse(&trace(verdict, 1, false, &[])).err().unwrap();
            assert!(
                err.context()
                    .iter()
                    .any(|(k, v)| k == "field" && v == "verdict")
            );
        }
        let err = parse(&trace("VALID_EXHAUSTIVE", 1, true, &[]))
            .err()
            .unwrap();
        assert!(
            err.context()
                .iter()
                .any(|(k, v)| k == "field" && v == "proof")
        );
        let err = parse(&trace("VALID_EXHAUSTIVE", 0, false, &[]))
            .err()
            .unwrap();
        assert!(
            err.context()
                .iter()
                .any(|(k, v)| k == "field" && v == "proof")
        );
    }

    #[test]
    fn the_key_follows_the_verdict_and_not_the_timing() {
        let first = parse(&trace("VALID_EXHAUSTIVE", 0, true, &[])).unwrap();
        let mut slower = trace("VALID_EXHAUSTIVE", 0, true, &[]);
        slower["metrics"]["elapsed_ms"] = json!(900);
        slower["replay_command"] = json!("tlc-rs -seed 7");
        assert_eq!(first.key, parse(&slower).unwrap().key);
        let other = parse(&trace("VALID_EXHAUSTIVE", 0, true, &["A"])).unwrap();
        assert_ne!(first.key, other.key);
        assert!(first.key.starts_with("tlc:") && first.key.len() == 20);
    }

    #[test]
    fn a_foreign_or_malformed_document_names_the_field() {
        let mut foreign = trace("VALID_EXHAUSTIVE", 0, true, &[]);
        foreign["schema"] = json!("other.v2");
        let err = parse(&foreign).err().unwrap();
        assert!(
            err.context()
                .iter()
                .any(|(k, v)| k == "field" && v == "schema")
        );
        let mut bad = trace("VALID_EXHAUSTIVE", 0, true, &[]);
        bad["dead_actions"] = json!("none");
        let err = parse(&bad).err().unwrap();
        assert!(
            err.context()
                .iter()
                .any(|(k, v)| k == "field" && v == "dead_actions")
        );
        let err = parse(&json!({"schema": SCHEMA})).err().unwrap();
        assert!(
            err.context()
                .iter()
                .any(|(k, v)| k == "field" && v == "verdict")
        );
    }

    #[test]
    fn merge_keeps_declared_metrics_and_refuses_doubles_or_none() {
        let derived = parse(&trace("VALID_EXHAUSTIVE", 0, true, &[]))
            .unwrap()
            .metrics;
        let declared = vec!["violations".to_string(), "speed".to_string()];
        let mut scores = BTreeMap::from([("speed".to_string(), 3.0)]);
        merge(&declared, derived.clone(), &mut scores).unwrap();
        assert_eq!(scores.len(), 2);
        assert_eq!(scores["violations"], 0.0);
        let mut doubled = BTreeMap::from([("violations".to_string(), 2.0)]);
        assert!(merge(&declared, derived.clone(), &mut doubled).is_err());
        let err = merge(&["speed".to_string()], derived, &mut BTreeMap::new())
            .err()
            .unwrap();
        assert!(
            err.context()
                .iter()
                .any(|(k, v)| k == "valid" && v.contains("proof"))
        );
    }
}
