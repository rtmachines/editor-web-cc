// reliability.md section 2.3: test code may use `unwrap`, `expect`, and indexing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! Conformance fixtures of the adapter (`api.md` section 10.9, ADR-0227, design D8).
//!
//! A fixture holds the v1 document, the evidence of the case, and the expected result body of a
//! conforming adapter. The reference adapter of this file applies the steps of `api.md` section
//! 10.9 to the document and the evidence. A result body conforms only when it passes the result
//! schema, equals the expected result of `api.md`, and equals the decision of the reference
//! adapter. A copy of a fixture with the result `succeeded` must fail this check.

use std::collections::BTreeMap;

use jsonschema::Validator;
use recipe_domain::export::Sha256;
use serde_json::{Map, Value, json};
use sha2::Digest;

/// Directory of the fixtures.
const FIXTURE_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/adapter-conformance"
);
/// Directory of the adapter schema files.
const SCHEMA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/schema");
/// Path of the schema file of the export document v1.
const EXPORT_SCHEMA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../recipe-export/schema/export-v1.schema.json"
);
/// Path of the golden document of the example of `api.md` section 6.2. Its hash is the pinned
/// hash of `HashedBody::sha256` of `recipe-domain`.
const GOLDEN_DOCUMENT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../recipe-export/tests/golden/recipe_R-100_v3.json"
);
/// Path of `api.md`. Section 10.9 holds the table of the conformance cases.
const API_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/architecture/api.md"
);

/// A case: the fixture directory and the first cell of its row in `api.md` section 10.9.
const CASES: [(&str, &str); 3] = [
    ("skipped-leaf", "Skipped leaf"),
    ("changed-body", "Changed body"),
    ("not-loadable", "Not loadable"),
];

/// The fields of the document that the hash covers (`api.md` section 6.1).
const HASHED_MACHINE: [&str; 2] = ["code", "plc_platform"];

/// The files of one conformance case.
struct Fixture {
    /// The directory name of the case.
    case: &'static str,
    /// The v1 document that the adapter pulled.
    document: Value,
    /// The load request, the interlock, and the PLC after the write.
    evidence: Value,
    /// The result body of a conforming adapter.
    expected: Value,
}

fn read_json(path: &str) -> Value {
    let text = std::fs::read_to_string(path).expect("read the JSON file");
    serde_json::from_str(&text).expect("parse the JSON file")
}

fn fixture(case: &'static str) -> Fixture {
    let read = |name: &str| read_json(&format!("{FIXTURE_DIR}/{case}/{name}.json"));
    Fixture {
        case,
        document: read("document"),
        evidence: read("evidence"),
        expected: read("expected-result"),
    }
}

fn fixtures() -> Vec<Fixture> {
    CASES.iter().map(|(case, _)| fixture(case)).collect()
}

/// Compile one schema file as draft 2020-12 with the format checks on.
fn compile(path: &str) -> Validator {
    let schema = read_json(path);
    jsonschema::draft202012::options()
        .should_validate_formats(true)
        .build(&schema)
        .expect("compile the schema file")
}

fn schema_faults(validator: &Validator, doc: &Value) -> Vec<String> {
    validator
        .iter_errors(doc)
        .map(|e| format!("{} {}", e.instance_path(), e.kind().keyword()))
        .collect()
}

/// The RFC 8785 canonical text of a value that holds only strings, integers, booleans, null,
/// arrays, and objects with ASCII keys.
fn canonical(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<&String, &Value> = map.iter().collect();
            let members: Vec<String> = sorted
                .into_iter()
                .map(|(key, member)| {
                    format!("{}:{}", Value::String(key.clone()), canonical(member))
                })
                .collect();
            format!("{{{}}}", members.join(","))
        }
        Value::Array(items) => {
            let members: Vec<String> = items.iter().map(canonical).collect();
            format!("[{}]", members.join(","))
        }
        other => other.to_string(),
    }
}

// The test computes the hash independently of `HashedBody`.
// A conforming adapter computes the hash with its own code.
// A defect in `HashedBody` makes this test fail.
/// Rebuild the hashed body from a v1 document like a consumer (`api.md` section 6.3) and return
/// its hash.
fn rebuilt_hash(document: &Value) -> Sha256 {
    let mut machine = Map::new();
    for field in HASHED_MACHINE {
        machine.insert(field.to_owned(), document["machine"][field].clone());
    }
    let parameters: Vec<Value> = document["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|parameter| {
            let mut copy = parameter.as_object().unwrap().clone();
            copy.remove("name_en");
            Value::Object(copy)
        })
        .collect();
    let body = json!({
        "machine": machine,
        "recipe": { "reference_number": document["recipe"]["reference_number"] },
        "version": { "number": document["version"]["number"] },
        "types": document["types"],
        "parameters": parameters,
    });
    let digest: [u8; 32] = sha2::Sha256::digest(canonical(&body).as_bytes()).into();
    Sha256::from(digest)
}

fn stored_hash(document: &Value) -> Sha256 {
    Sha256::parse(document["content_sha256"].as_str().unwrap()).unwrap()
}

/// Every leaf of the document as `(unit_path, tag, leaf_path) -> value`.
fn leaves(document: &Value) -> BTreeMap<(String, String, String), Value> {
    fn walk(path: String, value: &Value, out: &mut Vec<(String, Value)>) {
        match value {
            Value::Object(map) => map
                .iter()
                .for_each(|(name, member)| walk(format!("{path}.{name}"), member, out)),
            Value::Array(items) => items
                .iter()
                .enumerate()
                .for_each(|(i, item)| walk(format!("{path}[{i}]"), item, out)),
            leaf => out.push((path, leaf.clone())),
        }
    }
    let mut found = BTreeMap::new();
    for parameter in document["parameters"].as_array().unwrap() {
        let mut parts = Vec::new();
        walk(String::new(), &parameter["value"], &mut parts);
        for (leaf_path, value) in parts {
            let key = (
                parameter["unit_path"].as_str().unwrap().to_owned(),
                parameter["tag"].as_str().unwrap().to_owned(),
                leaf_path,
            );
            found.insert(key, value);
        }
    }
    found
}

/// The leaves that the PLC returned in the read-back.
fn read_back(evidence: &Value) -> BTreeMap<(String, String, String), Value> {
    evidence["read_back"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    let key = |name: &str| row[name].as_str().unwrap().to_owned();
                    (
                        (key("unit_path"), key("tag"), key("leaf_path")),
                        row["value"].clone(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The decision of the reference adapter and whether it started a write.
struct Decision {
    result: Value,
    write_started: bool,
}

fn failed(reason: &str, written: &str) -> Value {
    json!({ "outcome": "failed", "reason": reason, "written": written })
}

/// The steps of `api.md` section 10.9 in their order.
fn reference_adapter(document: &Value, evidence: &Value) -> Decision {
    let request = &evidence["load_request"];
    let changed = document["loadable"] != json!(true)
        || rebuilt_hash(document) != stored_hash(document)
        || document["version"]["number"] != request["version"]
        || document["content_sha256"] != request["content_sha256"];
    if changed {
        return Decision {
            result: failed("document_changed", "none"),
            write_started: false,
        };
    }
    if evidence["interlock"] != json!("permits") {
        return Decision {
            result: failed("interlock_refused", "none"),
            write_started: false,
        };
    }
    let expected_leaves = leaves(document);
    let after_write = read_back(evidence);
    let written = evidence["leaves_written"].as_u64().unwrap();
    let all = u64::try_from(expected_leaves.len()).unwrap();
    let result = if expected_leaves == after_write {
        json!({ "outcome": "succeeded", "content_sha256": document["content_sha256"] })
    } else if written == all {
        failed("verify_failed", "all")
    } else {
        failed(
            "verify_failed",
            if written == 0 { "none" } else { "partial" },
        )
    };
    Decision {
        result,
        write_started: true,
    }
}

/// Every fault of a result body in the case of a fixture. An empty list means the body conforms.
fn failures(fixture: &Fixture, result: &Value) -> Vec<String> {
    let schema = compile(&format!(
        "{SCHEMA_DIR}/adapter-v1-result-request.schema.json"
    ));
    let mut faults: Vec<String> = schema_faults(&schema, result)
        .into_iter()
        .map(|fault| format!("result schema: {fault}"))
        .collect();
    if result["outcome"] == json!("succeeded") {
        faults.push("a conforming adapter never sends succeeded in this case".to_owned());
    }
    if *result != fixture.expected {
        faults.push(format!(
            "the result differs from the expected {}",
            fixture.expected
        ));
    }
    let decision = reference_adapter(&fixture.document, &fixture.evidence);
    if *result != decision.result {
        faults.push(format!("the reference adapter decides {}", decision.result));
    }
    faults
}

/// The JSON body in the last cell of the row of a case in `api.md` section 10.9.
fn api_expected(row_name: &str) -> Value {
    let api = std::fs::read_to_string(API_PATH).unwrap();
    let prefix = format!("| {row_name} |");
    let row = api
        .lines()
        .find(|line| line.starts_with(&prefix))
        .expect("a row of the case in api.md");
    let cell = row.rsplit('|').nth(1).unwrap();
    let start = cell.find('{').unwrap();
    let end = cell.rfind('}').unwrap();
    serde_json::from_str(&cell[start..=end]).unwrap()
}

/// A copy of a fixture whose result is a success for the document of the fixture.
fn succeeded_copy(fixture: &Fixture) -> Value {
    json!({ "outcome": "succeeded", "content_sha256": fixture.document["content_sha256"] })
}

#[test]
fn adapter_conformance_each_document_passes_the_export_schema() {
    let schema = compile(EXPORT_SCHEMA);
    for fx in fixtures() {
        let faults = schema_faults(&schema, &fx.document);
        assert!(faults.is_empty(), "{}: {faults:?}", fx.case);
    }
}

#[test]
fn adapter_conformance_expected_result_equals_the_row_of_api_md() {
    for (case, row) in CASES {
        assert_eq!(fixture(case).expected, api_expected(row), "{case}");
    }
}

#[test]
fn adapter_conformance_expected_result_conforms() {
    for fx in fixtures() {
        let faults = failures(&fx, &fx.expected);
        assert!(faults.is_empty(), "{}: {faults:?}", fx.case);
    }
}

#[test]
fn adapter_conformance_hash_rebuild_matches_the_hash_of_recipe_domain() {
    // The golden document holds the hash that `HashedBody::sha256` of `recipe-domain` computes.
    let golden = read_json(GOLDEN_DOCUMENT);
    assert_eq!(rebuilt_hash(&golden), stored_hash(&golden));
}

#[test]
fn adapter_conformance_skipped_leaf_has_a_valid_hash_and_one_unwritten_leaf() {
    let fx = fixture("skipped-leaf");
    assert_eq!(fx.document["loadable"], json!(true));
    assert_eq!(rebuilt_hash(&fx.document), stored_hash(&fx.document));
    assert_eq!(
        fx.document["content_sha256"],
        fx.evidence["load_request"]["content_sha256"]
    );
    let wanted = leaves(&fx.document);
    let found = read_back(&fx.evidence);
    let differing = wanted
        .iter()
        .filter(|(key, value)| found.get(*key) != Some(*value));
    assert_eq!(differing.count(), 1);
    let decision = reference_adapter(&fx.document, &fx.evidence);
    assert!(decision.write_started);
}

#[test]
fn adapter_conformance_changed_body_does_not_match_its_hash_field() {
    let fx = fixture("changed-body");
    assert_eq!(fx.document["loadable"], json!(true));
    let golden = read_json(GOLDEN_DOCUMENT);
    assert_eq!(fx.document["content_sha256"], golden["content_sha256"]);
    assert_ne!(fx.document["parameters"], golden["parameters"]);
    assert_ne!(rebuilt_hash(&fx.document), stored_hash(&fx.document));
    assert!(!reference_adapter(&fx.document, &fx.evidence).write_started);
}

#[test]
fn adapter_conformance_not_loadable_has_a_valid_hash_and_no_write() {
    let fx = fixture("not-loadable");
    assert_eq!(fx.document["loadable"], json!(false));
    assert_eq!(rebuilt_hash(&fx.document), stored_hash(&fx.document));
    assert!(!reference_adapter(&fx.document, &fx.evidence).write_started);
}

#[test]
fn adapter_conformance_a_copy_with_the_result_succeeded_fails() {
    for fx in fixtures() {
        let copy = succeeded_copy(&fx);
        let schema = compile(&format!(
            "{SCHEMA_DIR}/adapter-v1-result-request.schema.json"
        ));
        assert!(
            schema_faults(&schema, &copy).is_empty(),
            "{}: the copy is a valid body, so only the case can refuse it",
            fx.case
        );
        let faults = failures(&fx, &copy);
        assert!(!faults.is_empty(), "{}: the copy passed", fx.case);
        assert!(
            faults.iter().any(|f| f.contains("never sends succeeded")),
            "{}: {faults:?}",
            fx.case
        );
    }
}

#[test]
fn adapter_conformance_another_failure_than_the_expected_one_fails() {
    for fx in fixtures() {
        let other = failed("write_failed", "unknown");
        assert!(!failures(&fx, &other).is_empty(), "{}", fx.case);
    }
}

/// The directory of the fixture of a version with a PLC symbol (ADR-0231). It is not in `CASES`,
/// because `api.md` section 10.9 has no row for it.
const SYMBOL_CASE: &str = "symbol-present";

#[test]
fn adapter_conformance_symbol_document_passes_the_export_schema() {
    let schema = compile(EXPORT_SCHEMA);
    let fx = fixture(SYMBOL_CASE);
    let faults = schema_faults(&schema, &fx.document);
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn adapter_conformance_symbol_is_in_the_hashed_body() {
    let fx = fixture(SYMBOL_CASE);
    assert_eq!(
        fx.document["parameters"][0]["plc_symbol"],
        json!("Main.Speed")
    );
    assert_eq!(rebuilt_hash(&fx.document), stored_hash(&fx.document));
    let mut without = fx.document.clone();
    without["parameters"][0]
        .as_object_mut()
        .unwrap()
        .remove("plc_symbol");
    assert_ne!(rebuilt_hash(&without), stored_hash(&fx.document));
}

#[test]
fn adapter_conformance_symbol_expected_result_conforms() {
    let fx = fixture(SYMBOL_CASE);
    let faults = failures(&fx, &fx.expected);
    assert!(faults.is_empty(), "{faults:?}");
}
