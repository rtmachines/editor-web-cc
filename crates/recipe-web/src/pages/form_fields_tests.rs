//! Tests of the shared parser of the field `machine_id` (task 3.1, ADR-0239 (n)).

use uuid::Uuid;

use super::form_fields::machine_id_field;
use crate::error::{FieldReason, WebError};

const MACHINE: &str = "6f1c1d2e-3a4b-4c5d-8e9f-0a1b2c3d4e5f";

fn is_reload(result: Result<recipe_domain::plant::MachineId, WebError>) -> bool {
    matches!(
        result,
        Err(WebError::BadRequest {
            field: "machine_id",
            reason: FieldReason::Reload,
        })
    )
}

#[test]
fn form_fields_a_missing_machine_id_gives_the_reload_line() {
    assert!(is_reload(machine_id_field(None)));
}

#[test]
fn form_fields_a_text_that_is_no_uuid_gives_the_reload_line() {
    for text in ["", "abc", " ", "6f1c1d2e3a4b4c5d8e9f0a1b2c3d4e5f"] {
        assert!(is_reload(machine_id_field(Some(text))), "{text:?}");
    }
}

#[test]
fn form_fields_a_hyphenated_uuid_gives_its_machine_id() {
    let id = machine_id_field(Some(MACHINE)).unwrap();
    assert_eq!(id.as_uuid(), &Uuid::parse_str(MACHINE).unwrap());
}
