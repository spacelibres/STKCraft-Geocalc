//! Structural checks only. Scientific sign-off requires the external review.
#![cfg(feature = "mcp")]
use serde_json::{json, Value};
use std::collections::BTreeSet;
use stkcraft_geocalc::mcp::Server;

const REGISTER: &str = include_str!("../docs/science/operations.csv");
const PLAN: &str = include_str!("../docs/science/PLAN.md");

fn families() -> BTreeSet<String> {
    let mut server = Server::default();
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},
        "clientInfo":{"name":"science-register","version":"1"}
    }});
    server.handle_message(&init.to_string()).unwrap();
    server.handle_message(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    let response = server
        .handle_message(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
        .unwrap();
    let value: Value = serde_json::from_str(&response).unwrap();
    let mut names = BTreeSet::new();
    for tool in value["result"]["tools"].as_array().unwrap() {
        let name = tool["name"].as_str().unwrap();
        if !matches!(
            name,
            "calculate_csv"
                | "numerical_profiles"
                | "dsk_ray_probe"
                | "frame_transform_probe"
                | "ck_pointing_probe"
                | "pck_constants_probe"
        ) {
            assert!(names.insert(name.to_owned()), "duplicate tool {name}");
        }
    }
    assert_eq!(names.len(), 24);
    assert_eq!(names.iter().filter(|n| n.starts_with("gf_")).count(), 11);
    names
}

fn validate(data: &str, expected: &BTreeSet<String>) -> Result<(), String> {
    let mut lines = data.lines();
    if lines.next() != Some("operation,contract,comparator,package,status") {
        return Err("invalid register header".into());
    }
    let mut missing = expected.clone();
    for line in lines {
        let fields: Vec<_> = line.split(',').collect();
        let [name, contract, reference, package, status] = fields.as_slice() else {
            return Err(format!("invalid row {line}"));
        };
        if !missing.remove(*name) || contract.trim().is_empty()
            || !reference.split('+').all(|r| r.len()>2 && r.ends_with("_c"))
            || !matches!(*package,"SCI-025"|"SCI-026"|"SCI-027"|"SCI-028"|"SCI-029")
            || !PLAN.contains(&format!("| {package} |"))
            || name.starts_with("gf_") != (*package=="SCI-029")
            // Promotion needs a reviewed evidence record and a corresponding gate.
            || !matches!(*status,"OPEN"|"FAIL")
        {
            return Err(format!("unrecognized or unsupported review row {line}"));
        }
    }
    if !missing.is_empty() {
        return Err(format!("missing operations {missing:?}"));
    }
    Ok(())
}

#[test]
fn register_tracks_discovered_families() {
    validate(REGISTER, &families()).unwrap();
}

#[test]
fn reject_missing_duplicate_unsubstantiated_and_unassigned_rows() {
    let names = families();
    let row = REGISTER.lines().nth(1).unwrap();
    for damaged in [
        REGISTER.replacen(row, "", 1).replace("\n\n", "\n"),
        format!("{REGISTER}{row}\n"),
        REGISTER.replacen(",OPEN", ",PASS", 1),
        REGISTER.replacen("SCI-027", "SCI-999", 1),
        REGISTER.replacen("spkezr_c", "", 1),
    ] {
        assert!(validate(&damaged, &names).is_err());
    }
}

#[test]
fn evidence_resources_respect_open_and_failed_scopes() {
    let mut server = Server::default();
    let mut read = |uri: &str| {
        let request = json!({"jsonrpc":"2.0","id":1,"method":"resources/read","params":{
 "_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"test","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}},"uri":uri}});
        serde_json::from_str::<Value>(&server.handle_message(&request.to_string()).unwrap())
            .unwrap()
    };
    let report = read("geocalc://science");
    assert_eq!(
        report["result"]["contents"][0]["text"],
        include_str!("../docs/science/REVIEW-035.md")
    );
    let scale = read("geocalc://quaternion-scale");
    let history = read("geocalc://ck-history");
    let scope = history["result"]["contents"][0]["text"].as_str().unwrap();
    assert_eq!(scope, include_str!("../docs/science/REVIEW-040.md"));
    for term in [
        "SCI-025",
        "FAIL",
        "ck_batch_reset",
        "ck_rate_change",
        "query_history",
        "60,198",
    ] {
        assert!(scope.contains(term), "missing {term}");
    }
    let review = scale["result"]["contents"][0]["text"].as_str().unwrap();
    assert_eq!(review, include_str!("../docs/science/REVIEW-039.md"));
    for term in [
        "SCI-025",
        "FAIL",
        "q_rate_scale",
        "binary64",
        "quaternion_policy",
        "60,198",
    ] {
        assert!(review.contains(term), "missing {term}");
    }
    let ck_uri = "geocalc://ck-layout";
    let layout = read(ck_uri);
    let layout = layout["result"]["contents"][0]["text"].as_str().unwrap();
    assert_eq!(layout, include_str!("../docs/science/REVIEW-038.md"));
    for term in [
        "SCI-025",
        "FAIL",
        "ck2_count",
        "from_buffers",
        "ticks",
        "Rust correspondence",
    ] {
        assert!(layout.contains(term), "missing {term}");
    }
    let uri = "geocalc://direction-angles";
    let direction = read(uri);
    let text = direction["result"]["contents"][0]["text"].as_str().unwrap();
    for term in [
        "SCI-027",
        "OPEN",
        "binary64",
        "checked_separation",
        "radians",
        "cone_half_chord",
    ] {
        assert!(text.contains(term), "missing {term}");
    }
    let list = json!({"jsonrpc":"2.0","id":2,"method":"resources/list","params":{
        "_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"test","version":"1"},"io.modelcontextprotocol/clientCapabilities":{}}}});
    let data = read("geocalc://operations");
    assert_eq!(data["result"]["contents"][0]["text"], REGISTER);
    assert_eq!(REGISTER.lines().filter(|l| l.ends_with(",FAIL")).count(), 2);
    assert_eq!(
        REGISTER.lines().filter(|l| l.ends_with(",OPEN")).count(),
        22
    );
    assert_eq!(read("geocalc://missing")["error"]["code"], -32602);
    let resources: Value =
        serde_json::from_str(&server.handle_message(&list.to_string()).unwrap()).unwrap();
    let rows = resources["result"]["resources"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .filter(|r| r["uri"] == ck_uri && r["mimeType"] == "text/markdown")
            .count(),
        1
    );
    assert_eq!(
        rows.iter()
            .filter(|r| r["uri"] == uri && r["mimeType"] == "text/markdown")
            .count(),
        1
    );
}
