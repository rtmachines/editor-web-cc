//! Tests of `new_load_request_id`.

#![allow(clippy::unwrap_used)]
// Allowed in test code by reliability.md section 2.3.

use recipe_domain::machine_link::LoadRequestId;

use super::new_load_request_id;

#[test]
fn two_fresh_load_request_ids_differ() {
    let first = new_load_request_id().unwrap();
    let second = new_load_request_id().unwrap();
    assert_ne!(first, second);
}

#[test]
fn a_fresh_load_request_id_parses_back_to_itself() {
    let fresh = new_load_request_id().unwrap();
    assert_eq!(LoadRequestId::parse(&fresh.to_string()), Ok(fresh));
}
