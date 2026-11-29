// reliability.md section 2.3: test code may use `unwrap`, `expect`, and indexing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

//! Golden tests of the adapter schema files (design D4 and D8, `api.md` section 10).
//!
//! Each example is a copy of an example of `api.md` section 10. Each bad case changes
//! one field of a valid body and expects the schema to refuse it.

use jsonschema::Validator;
use serde_json::{Value, json};

/// Directory of the adapter schema files.
const SCHEMA_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/schema");

/// The hash of the examples of `api.md` section 10.
const HASH: &str = "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf";

/// Status report of `api.md` section 10.4.
const REPORT_REQUEST: &str = r#"{
  "run_id": "0193a1f0-5b2c-7d4e-8a61-3c9d2e1f4b70",
  "seq": 1042,
  "machines": [
    {
      "code": "M12",
      "state": "ready_for_changeover",
      "loaded": { "reference_number": "R-100", "version": 3, "content_sha256": "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf" },
      "claim": null
    }
  ]
}"#;

/// Answer of a status report of `api.md` section 10.4.
const REPORT_ANSWER: &str = r#"{
  "machines": [
    {
      "machine_code": "M12",
      "entry_result": null,
      "pending": null,
      "claimed": {
        "request_id": "0193a4c2-7d1e-7b3a-9f20-4c5d6e7f8a9b",
        "machine_code": "M12",
        "reference_number": "R-100",
        "version": 3,
        "content_sha256": "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf",
        "document": "/export/v1/machines/M12/recipes/R-100/approved"
      },
      "claim_lost": null
    },
    {
      "machine_code": "M13",
      "entry_result": "E-LNK-016",
      "claim_lost": "0193a4c2-7d1e-7b3a-9f20-4c5d6e7f8a9c"
    },
    {
      "machine_code": "M99",
      "entry_result": "E-PLT-019"
    }
  ]
}"#;

/// Answer of a claim of `api.md` section 10.6.
const CLAIM_ANSWER: &str = r#"{
  "request_id": "0193a4c2-7d1e-7b3a-9f20-4c5d6e7f8a9b",
  "machine_code": "M12",
  "reference_number": "R-100",
  "version": 3,
  "content_sha256": "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf",
  "document": "/export/v1/machines/M12/recipes/R-100/approved",
  "result_deadline": "2026-11-28T10:15:00Z"
}"#;

/// Result body of a success of `api.md` section 10.7.
const RESULT_SUCCEEDED: &str = r#"{ "outcome": "succeeded", "content_sha256": "939969279fd9262291a98b40883264b6c96f541f95a281d4c1e0b6b16613d3cf" }"#;

/// Result body of a failure of `api.md` section 10.7.
const RESULT_FAILED: &str = r#"{ "outcome": "failed", "reason": "interlock_refused", "written": "none", "vendor_code": 1793 }"#;

/// Answer of a success of `api.md` section 10.7.
const RESULT_ANSWER_SUCCEEDED: &str = r#"{ "outcome": "succeeded" }"#;

/// Answer of a failure of `api.md` section 10.7.
const RESULT_ANSWER_FAILED: &str =
    r#"{ "outcome": "failed", "reason": "hash_mismatch", "written": "all" }"#;

/// Error answers of `api.md` section 10.2.
const ERROR_ANSWERS: [&str; 2] = [
    r#"{ "code": "E-LNK-009", "message": "Treść żądania jest nieprawidłowa.", "request_id": "0193a4c2-9a10-7e5d-b142-6e7f8a9b0c1d", "path": "$" }"#,
    r#"{ "code": "E-LNK-009", "message": "Treść żądania jest nieprawidłowa.", "request_id": "0193a4c2-9a11-7f6e-8253-7f8a9b0c1d2e", "path": "$.machines[0].state" }"#,
];

/// Compile one schema file as draft 2020-12 with the format checks on.
fn validator(file: &str) -> Validator {
    let path = format!("{SCHEMA_DIR}/adapter-v1-{file}.schema.json");
    let text = std::fs::read_to_string(&path).expect("read the schema file");
    let schema: Value = serde_json::from_str(&text).expect("parse the schema file");
    jsonschema::draft202012::options()
        .should_validate_formats(true)
        .build(&schema)
        .expect("compile the schema file")
}

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).expect("parse the example")
}

/// The example after one change.
fn changed(text: &str, change: impl FnOnce(&mut Value)) -> Value {
    let mut doc = parsed(text);
    change(&mut doc);
    doc
}

fn accepts(file: &str, doc: &Value) -> bool {
    validator(file).is_valid(doc)
}

#[test]
fn adapter_schema_each_example_passes_its_schema() {
    let cases = [
        ("report-request", REPORT_REQUEST),
        ("report-answer", REPORT_ANSWER),
        ("claim-answer", CLAIM_ANSWER),
        ("result-request", RESULT_SUCCEEDED),
        ("result-request", RESULT_FAILED),
        ("result-answer", RESULT_ANSWER_SUCCEEDED),
        ("result-answer", RESULT_ANSWER_FAILED),
        ("error-answer", ERROR_ANSWERS[0]),
        ("error-answer", ERROR_ANSWERS[1]),
        ("claim-request", "{}"),
    ];
    for (file, text) in cases {
        let doc = parsed(text);
        let failures: Vec<String> = validator(file)
            .iter_errors(&doc)
            .map(|e| format!("{} {}", e.instance_path(), e.kind().keyword()))
            .collect();
        assert!(failures.is_empty(), "{file}: {text}: {failures:?}");
    }
}

#[test]
fn adapter_schema_document_path_is_the_basic_export_route() {
    let report = parsed(REPORT_ANSWER);
    let claimed = report["machines"][0]["claimed"].clone();
    let claim = parsed(CLAIM_ANSWER);
    for answer in [claimed, claim] {
        let document = answer["document"].as_str().unwrap();
        let code = answer["machine_code"].as_str().unwrap();
        let reference = answer["reference_number"].as_str().unwrap();
        assert_eq!(
            document,
            format!("/export/v1/machines/{code}/recipes/{reference}/approved")
        );
    }
}

#[test]
fn adapter_schema_document_path_other_than_the_route_is_refused() {
    for bad in [
        "/export/v2/machines/M12/recipes/R-100/approved",
        "/export/v1/machines/M12/recipes/R-100/units/U1/approved",
        "/export/v1/machines/M12/recipes/R-100/approved?x=1",
        "https://host/export/v1/machines/M12/recipes/R-100/approved",
        "",
    ] {
        let claim = changed(CLAIM_ANSWER, |d| d["document"] = json!(bad));
        assert!(!accepts("claim-answer", &claim), "{bad}");
    }
}

#[test]
fn adapter_schema_result_refuses_hash_mismatch_and_a_short_hash() {
    let mismatch = changed(RESULT_FAILED, |d| d["reason"] = json!("hash_mismatch"));
    assert!(!accepts("result-request", &mismatch));
    let short = changed(RESULT_SUCCEEDED, |d| {
        d["content_sha256"] = json!(&HASH[..63])
    });
    assert!(!accepts("result-request", &short));
    let long = changed(RESULT_SUCCEEDED, |d| {
        d["content_sha256"] = json!(format!("{HASH}0"));
    });
    assert!(!accepts("result-request", &long));
    let upper = changed(RESULT_SUCCEEDED, |d| {
        d["content_sha256"] = json!(HASH.to_uppercase());
    });
    assert!(!accepts("result-request", &upper));
}

#[test]
fn adapter_schema_result_accepts_written_unknown_and_each_reason() {
    for written in ["none", "partial", "all", "unknown"] {
        let doc = changed(RESULT_FAILED, |d| d["written"] = json!(written));
        assert!(accepts("result-request", &doc), "{written}");
    }
    for reason in [
        "machine_not_ready",
        "interlock_refused",
        "plc_unreachable",
        "write_failed",
        "verify_failed",
        "document_changed",
        "adapter_restarted",
        "other",
    ] {
        let doc = changed(RESULT_FAILED, |d| d["reason"] = json!(reason));
        assert!(accepts("result-request", &doc), "{reason}");
    }
}

#[test]
fn adapter_schema_result_pairs_the_fields_with_the_outcome() {
    let bad = [
        changed(RESULT_SUCCEEDED, |d| d["reason"] = json!("other")),
        changed(RESULT_SUCCEEDED, |d| d["written"] = json!("none")),
        changed(RESULT_SUCCEEDED, |d| {
            d.as_object_mut().unwrap().remove("content_sha256");
        }),
        changed(RESULT_FAILED, |d| d["content_sha256"] = json!(HASH)),
        changed(RESULT_FAILED, |d| {
            d.as_object_mut().unwrap().remove("reason");
        }),
        changed(RESULT_FAILED, |d| {
            d.as_object_mut().unwrap().remove("written");
        }),
        changed(RESULT_FAILED, |d| d["outcome"] = json!("pending")),
        changed(RESULT_FAILED, |d| d["note"] = json!("free text")),
        changed(RESULT_FAILED, |d| d["written"] = json!("some")),
    ];
    for doc in bad {
        assert!(!accepts("result-request", &doc), "{doc}");
    }
    let without_vendor = changed(RESULT_FAILED, |d| {
        d.as_object_mut().unwrap().remove("vendor_code");
    });
    assert!(accepts("result-request", &without_vendor));
}

#[test]
fn adapter_schema_result_vendor_code_is_an_integer_of_32_bits_without_sign() {
    for good in [json!(0), json!(4_294_967_295_u64)] {
        let doc = changed(RESULT_FAILED, |d| d["vendor_code"] = good.clone());
        assert!(accepts("result-request", &doc), "{good}");
    }
    for bad in [
        json!(-1),
        json!(4_294_967_296_u64),
        json!(1.5),
        json!("1793"),
        Value::Null,
    ] {
        let doc = changed(RESULT_FAILED, |d| d["vendor_code"] = bad.clone());
        assert!(!accepts("result-request", &doc), "{bad}");
    }
}

#[test]
fn adapter_schema_result_answer_pairs_the_fields_with_the_outcome() {
    let bad = [
        changed(RESULT_ANSWER_SUCCEEDED, |d| {
            d["content_sha256"] = json!(HASH)
        }),
        changed(RESULT_ANSWER_SUCCEEDED, |d| d["reason"] = json!("other")),
        changed(RESULT_ANSWER_FAILED, |d| {
            d.as_object_mut().unwrap().remove("reason");
        }),
        changed(RESULT_ANSWER_FAILED, |d| d["vendor_code"] = json!(1)),
        changed(RESULT_ANSWER_FAILED, |d| d["reason"] = json!("unheard_of")),
    ];
    for doc in bad {
        assert!(!accepts("result-answer", &doc), "{doc}");
    }
    let other_reason = changed(RESULT_ANSWER_FAILED, |d| {
        d["reason"] = json!("verify_failed")
    });
    assert!(accepts("result-answer", &other_reason));
}

#[test]
fn adapter_schema_claim_request_is_the_empty_object() {
    assert!(accepts("claim-request", &json!({})));
    for bad in [json!({ "a": 1 }), json!([]), json!(null), json!("{}")] {
        assert!(!accepts("claim-request", &bad), "{bad}");
    }
}

#[test]
fn adapter_schema_report_request_refuses_a_bad_field() {
    let bad = [
        changed(REPORT_REQUEST, |d| d["extra"] = json!(1)),
        changed(REPORT_REQUEST, |d| d["run_id"] = json!("not-a-uuid")),
        changed(REPORT_REQUEST, |d| d["seq"] = json!(-1)),
        changed(REPORT_REQUEST, |d| d["seq"] = json!("1")),
        changed(REPORT_REQUEST, |d| {
            d["machines"][0]["state"] = json!("idle")
        }),
        changed(REPORT_REQUEST, |d| d["machines"][0]["code"] = json!("M0")),
        changed(REPORT_REQUEST, |d| {
            d["machines"][0]["code"] = json!("M12345678")
        }),
        changed(REPORT_REQUEST, |d| d["machines"][0]["claim"] = json!("x")),
        changed(REPORT_REQUEST, |d| d["machines"][0]["extra"] = json!(1)),
        changed(REPORT_REQUEST, |d| {
            d["machines"][0]["loaded"]["version"] = json!(0)
        }),
        changed(REPORT_REQUEST, |d| {
            d["machines"][0]["loaded"]["version"] = json!(2_147_483_648_u64);
        }),
        changed(REPORT_REQUEST, |d| {
            d["machines"][0]["loaded"]["reference_number"] = json!("-R");
        }),
        changed(REPORT_REQUEST, |d| {
            d["machines"][0]["loaded"]["content_sha256"] = json!(&HASH[..63]);
        }),
        changed(REPORT_REQUEST, |d| {
            d["machines"][0]["loaded"]
                .as_object_mut()
                .unwrap()
                .remove("version");
        }),
        changed(REPORT_REQUEST, |d| d["machines"] = json!([])),
        changed(REPORT_REQUEST, |d| {
            d.as_object_mut().unwrap().remove("run_id");
        }),
    ];
    for doc in bad {
        assert!(!accepts("report-request", &doc), "{doc}");
    }
}

#[test]
fn adapter_schema_report_request_accepts_its_bounds() {
    let limits = changed(REPORT_REQUEST, |d| {
        d["seq"] = json!(0);
        d["machines"][0]["code"] = json!("M9999999");
        d["machines"][0]["loaded"]["version"] = json!(2_147_483_647);
        d["machines"][0]["loaded"]["reference_number"] = json!("r-100");
    });
    assert!(accepts("report-request", &limits));
    let max_seq: Value =
        serde_json::from_str(&REPORT_REQUEST.replace("1042", "9223372036854775807")).unwrap();
    assert!(accepts("report-request", &max_seq));
    let over: Value =
        serde_json::from_str(&REPORT_REQUEST.replace("1042", "9223372036854775808")).unwrap();
    assert!(!accepts("report-request", &over));
    let unknown_loaded = changed(REPORT_REQUEST, |d| d["machines"][0]["loaded"] = Value::Null);
    assert!(accepts("report-request", &unknown_loaded));
    let claiming = changed(REPORT_REQUEST, |d| {
        d["machines"][0]["claim"] = json!("0193a4c2-7d1e-7b3a-9f20-4c5d6e7f8a9b");
    });
    assert!(accepts("report-request", &claiming));
    for state in ["ready_for_changeover", "running", "stopped", "fault"] {
        let doc = changed(REPORT_REQUEST, |d| d["machines"][0]["state"] = json!(state));
        assert!(accepts("report-request", &doc), "{state}");
    }
}

#[test]
fn adapter_schema_report_answer_holds_only_the_fields_of_its_entry_result() {
    let bad = [
        changed(REPORT_ANSWER, |d| {
            d["machines"][0]["entry_result"] = json!("E-LNK-099")
        }),
        changed(REPORT_ANSWER, |d| {
            d["machines"][0].as_object_mut().unwrap().remove("pending");
        }),
        changed(REPORT_ANSWER, |d| d["machines"][1]["pending"] = json!(null)),
        changed(REPORT_ANSWER, |d| {
            d["machines"][2]["claim_lost"] = json!(null)
        }),
        changed(REPORT_ANSWER, |d| {
            d["machines"][2]["entry_result"] = json!(null)
        }),
        changed(REPORT_ANSWER, |d| {
            d["machines"][0]["claimed"]["document"] = json!("/x")
        }),
        changed(REPORT_ANSWER, |d| {
            d["machines"][0]["claimed"]["parameters"] = json!([])
        }),
        changed(REPORT_ANSWER, |d| {
            d["machines"][0]["claimed"]["result_deadline"] = json!("2026-11-28T10:15:00Z");
        }),
    ];
    for doc in bad {
        assert!(!accepts("report-answer", &doc), "{doc}");
    }
}

#[test]
fn adapter_schema_report_answer_accepts_each_entry_result() {
    for code in ["E-PLT-019", "E-PLT-010"] {
        let doc = changed(REPORT_ANSWER, |d| {
            d["machines"][2]["entry_result"] = json!(code)
        });
        assert!(accepts("report-answer", &doc), "{code}");
    }
    for code in ["E-LNK-012", "E-LNK-016"] {
        let doc = changed(REPORT_ANSWER, |d| {
            d["machines"][1]["entry_result"] = json!(code)
        });
        assert!(accepts("report-answer", &doc), "{code}");
    }
}

#[test]
fn adapter_schema_claim_answer_needs_a_deadline_in_whole_seconds_utc() {
    for bad in [
        "2026-11-28T10:15:00.500Z",
        "2026-11-28T10:15:00+00:00",
        "2026-11-28 10:15:00Z",
        "2026-13-28T10:15:00Z",
    ] {
        let doc = changed(CLAIM_ANSWER, |d| d["result_deadline"] = json!(bad));
        assert!(!accepts("claim-answer", &doc), "{bad}");
    }
    let missing = changed(CLAIM_ANSWER, |d| {
        d.as_object_mut().unwrap().remove("result_deadline");
    });
    assert!(!accepts("claim-answer", &missing));
}

#[test]
fn adapter_schema_error_answer_has_path_only_with_e_lnk_009() {
    let no_path = changed(ERROR_ANSWERS[0], |d| {
        d.as_object_mut().unwrap().remove("path");
    });
    assert!(!accepts("error-answer", &no_path));
    let other_code = changed(ERROR_ANSWERS[0], |d| d["code"] = json!("E-WEB-003"));
    assert!(!accepts("error-answer", &other_code));
    let plain = json!({
        "code": "E-WEB-003",
        "message": "The request body is too large.",
        "request_id": "0193a4c2-9a10-7e5d-b142-6e7f8a9b0c1d"
    });
    assert!(accepts("error-answer", &plain));
    let bad_code = changed(ERROR_ANSWERS[0], |d| d["code"] = json!("LNK-9"));
    assert!(!accepts("error-answer", &bad_code));
    let extra = changed(ERROR_ANSWERS[0], |d| d["detail"] = json!("x"));
    assert!(!accepts("error-answer", &extra));
}
