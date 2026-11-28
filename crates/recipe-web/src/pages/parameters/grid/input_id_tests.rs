//! Tests of the `Display` text of each kind of input `id` (change `grid-build-memory`, D6).

use super::{InputId, LimitField};

#[test]
fn input_id_a_value_input_writes_value_and_its_number() {
    assert_eq!(InputId::Value(0).to_string(), "value-0");
    assert_eq!(InputId::Value(12).to_string(), "value-12");
}

#[test]
fn input_id_a_limit_input_writes_limits_its_index_and_its_field() {
    let id = |index, field| InputId::Limit { index, field }.to_string();
    assert_eq!(id(0, LimitField::Min), "limits-0-min");
    assert_eq!(id(3, LimitField::Max), "limits-3-max");
    assert_eq!(id(10, LimitField::MaxLength), "limits-10-max_length");
}
