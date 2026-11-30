//! Golden tests of the optional field `parameters[].plc_symbol` (ADR-0231, design D7).
//!
//! The module belongs to `golden.rs`. It reuses the private helpers of that file. The version
//! `R-400` v1 has two parameters. `SPEED` has a symbol and `ZONE1` has none.

use recipe_domain::export::{
    DocumentFacts, ExportHeader, ExportStatus, HashedBody, ScopeBody, ScopeFacts,
};
use recipe_domain::plant::{MachineCode, S7Address, StringEncoding, UnitPath};
use recipe_domain::recipe::{
    Ordinal, Parameter, ParameterId, ParameterKey, ParameterTag, PlcSymbol, ReferenceNumber,
    StoredParameter, StoredValue,
};
use recipe_domain::text::{LongText, Text};
use serde_json::Value;
use uuid::Uuid;

use super::{
    INT, PLATFORM, SCHEMA_PATH, SCHEMA_V2_PATH, ZONE_TEMP, assert_passes_schema,
    consumer_scope_body, facts, golden, jcs_sha256_hex, range, text_member, type_id, unit_id,
    units, utc, validator_of, written, written_scoped,
};

/// The golden file of the v1 document with a symbol.
const V1_FILE: &str = "recipe_R-400_v1_PlcSymbol.json";
/// The golden file of the v2 document of the unit `U1` with a symbol.
const V2_FILE: &str = "recipe_R-400_v1_U1_PlcSymbol.json";
/// A symbol with a quote and a backslash, so the golden file pins the JSON escapes.
const SPEED_SYMBOL: &str = r#"GVL.Recipe."Line speed"\rate"#;

/// One parameter of the version `R-400`.
fn symbol_parameter(
    (n, key, unit, tag): (u32, &str, &str, &str),
    plc_type: &str,
    plc_symbol: Option<&str>,
    value: &str,
) -> Parameter {
    let json: Value = serde_json::from_str(value).unwrap();
    Parameter::from(StoredParameter {
        id: ParameterId::from(Uuid::from_u128(u128::from(n))),
        key: ParameterKey::parse(key).unwrap(),
        unit: unit_id(unit),
        tag: ParameterTag::parse(tag).unwrap(),
        name_en: Text::parse(tag).unwrap(),
        description_en: LongText::parse("Not in the document").unwrap(),
        translations: Vec::new(),
        plc_type: type_id(plc_type),
        s7_address: Some(S7Address::parse("DB1.DBW0").unwrap()),
        plc_symbol: plc_symbol.map(|text| PlcSymbol::parse(text).unwrap()),
        limits: vec![range("", 10, 250)],
        value: StoredValue::from(json),
        ordinal: Ordinal::parse(n).unwrap(),
    })
}

fn symbol_parameters() -> Vec<Parameter> {
    vec![
        symbol_parameter(
            (1, "1f3a6b2c-8d9e-4f00-a1b2-c3d4e5f60718", "U1", "SPEED"),
            INT,
            Some(SPEED_SYMBOL),
            "120",
        ),
        symbol_parameter(
            (2, "9a8b7c6d-5e4f-4321-b0a9-8f7e6d5c4b3a", "U1.2", "ZONE1"),
            ZONE_TEMP,
            None,
            r#"{"setpoint": 72.5, "label": "Z1"}"#,
        ),
    ]
}

fn symbol_body(parameters: &[Parameter]) -> HashedBody {
    let header = ExportHeader {
        machine: MachineCode::parse("M12").unwrap(),
        platform: PLATFORM,
        reference: ReferenceNumber::parse("R-400").unwrap(),
        version: 1,
    };
    let trees = super::trees(PLATFORM);
    HashedBody::build(&header, parameters, &units(PLATFORM), &trees).unwrap()
}

/// The body and the facts of the v1 document with a symbol.
fn symbol_document() -> (HashedBody, DocumentFacts) {
    let parameters = symbol_parameters();
    let body = symbol_body(&parameters);
    let times = (
        utc(2026, (10, 12), (9, 30, 0)),
        utc(2026, (10, 11), (14, 2, 10)),
    );
    let facts = facts(&body, &parameters, ExportStatus::Approved, times);
    (body, facts)
}

/// The scope body and the facts of the unit `U1` of the same version.
fn symbol_scope() -> (ScopeBody, ScopeFacts) {
    let (whole, document) = symbol_document();
    let scope = ScopeBody::build(
        &whole,
        &UnitPath::parse("U1").unwrap(),
        StringEncoding::Latin1,
    );
    let facts = ScopeFacts {
        document,
        scope_sha256: scope.sha256().unwrap(),
    };
    (scope, facts)
}

/// The names of the keys of the first parameter object in the order of the text.
fn first_parameter_keys(text: &str) -> Vec<&str> {
    let (_, tail) = text.split_once("\"parameters\": [").unwrap();
    tail.lines()
        .skip(2)
        .take_while(|line| line.starts_with("      "))
        .filter_map(|line| line.strip_prefix("      \""))
        .filter_map(|rest| rest.split_once('"'))
        .map(|(key, _)| key)
        .collect()
}

#[test]
fn v1_writer_output_with_a_symbol_equals_its_golden_file() {
    assert_eq!(written(symbol_document()), golden(V1_FILE));
}

#[test]
fn v2_writer_output_with_a_symbol_equals_its_golden_file() {
    assert_eq!(written_scoped(symbol_scope()), golden(V2_FILE));
}

#[test]
fn golden_files_with_a_symbol_pass_their_schema_files() {
    for (file, schema) in [(V1_FILE, SCHEMA_PATH), (V2_FILE, SCHEMA_V2_PATH)] {
        let doc: Value = serde_json::from_str(&golden(file)).unwrap();
        assert_passes_schema(&validator_of(schema), &doc, file);
    }
}

#[test]
fn golden_files_hold_the_symbol_only_on_the_parameter_that_has_one() {
    for file in [V1_FILE, V2_FILE] {
        let doc: Value = serde_json::from_str(&golden(file)).unwrap();
        let parameters = doc["parameters"].as_array().unwrap();
        assert_eq!(parameters.len(), 2, "{file}");
        assert_eq!(parameters[0]["plc_symbol"], SPEED_SYMBOL, "{file}");
        assert!(parameters[1].get("plc_symbol").is_none(), "{file}");
    }
}

#[test]
fn golden_files_write_the_symbol_directly_after_the_s7_address() {
    for file in [V1_FILE, V2_FILE] {
        assert_eq!(
            first_parameter_keys(&golden(file)),
            [
                "unit_path",
                "tag",
                "key",
                "name_en",
                "type_id",
                "s7_address",
                "plc_symbol",
                "limits",
                "value",
            ],
            "{file}"
        );
    }
}

#[test]
fn golden_files_hold_the_hashes_of_the_domain() {
    let (body, _) = symbol_document();
    let (scope, _) = symbol_scope();
    let v1: Value = serde_json::from_str(&golden(V1_FILE)).unwrap();
    let v2: Value = serde_json::from_str(&golden(V2_FILE)).unwrap();
    let content = body.sha256().unwrap().to_string();
    assert_eq!(v1["content_sha256"], content);
    assert_eq!(v2["content_sha256"], content);
    assert_eq!(v2["scope_sha256"], scope.sha256().unwrap().to_string());
}

/// A consumer that builds the hashed body from the document keeps the symbol (`api.md` §6.4).
/// The scope body of the whole version `U1` and the v1 hashed body differ only by `scope`.
#[test]
fn consumer_rebuilds_both_hashes_of_the_documents_with_a_symbol() {
    let v1: Value = serde_json::from_str(&golden(V1_FILE)).unwrap();
    let mut whole_body = consumer_scope_body(&v1);
    whole_body.as_object_mut().unwrap().remove("scope");
    assert_eq!(
        jcs_sha256_hex(&whole_body),
        text_member(&v1, "content_sha256")
    );

    let v2: Value = serde_json::from_str(&golden(V2_FILE)).unwrap();
    let scope_body = consumer_scope_body(&v2);
    assert_eq!(
        jcs_sha256_hex(&scope_body),
        text_member(&v2, "scope_sha256")
    );
}

/// A consumer that drops the symbol gets another hash. The hash therefore covers the field.
#[test]
fn consumer_hash_changes_when_the_symbol_is_dropped() {
    let mut v2: Value = serde_json::from_str(&golden(V2_FILE)).unwrap();
    v2["parameters"][0]
        .as_object_mut()
        .unwrap()
        .remove("plc_symbol");
    assert_ne!(
        jcs_sha256_hex(&consumer_scope_body(&v2)),
        text_member(&v2, "scope_sha256")
    );
}

/// A parameter without a symbol writes no `plc_symbol` and never a null (ADR-0231 (q)).
#[test]
fn writer_output_without_a_symbol_has_no_plc_symbol_key() {
    let text = written(super::example());
    assert!(!text.contains("plc_symbol"), "{text}");
}
