//! Route tests of the leaf path check of the preview of `fields=1` (task 4.2, design D7, ADR-0244).
//!
//! A preview that adds an array row refuses a leaf path above `budget.leaf_path_bytes`. The line
//! `E-PLT-018` stands under the input `type`. The form keeps the grid of the previous preview type.

use std::collections::BTreeSet;

use axum::http::StatusCode;
use recipe_app::memory::seed_type_id;
use recipe_domain::plant::{
    MemberName, PlcPlatform, PlcType, PlcTypeId, PlcTypeRecord, Primitive, RecordShape, TypeMember,
    TypeName,
};
use uuid::Uuid;

use super::test_kit::{ADD, INT_FIELDS, assert_panel_error, changed, post_htmx};
use crate::pages::recipes::test_world::recipe_world;
use crate::test_support::plant::World;

/// The member name of the inner struct. The leaf path of the type below has 129 bytes.
const INNER_MEMBER_LEN: usize = 61;
/// The member name of the outer struct. The path `.m...m.n...n` has 126 bytes, and `[1]` adds 3.
const OUTER_MEMBER_LEN: usize = 63;
/// The identifier of `ST_LongInner@1`.
const INNER_ID: u128 = 0x7357_0912_0000_0000_0000_0000_0000_0001;
/// The identifier of `ST_Long@1`.
const OUTER_ID: u128 = 0x7357_0912_0000_0000_0000_0000_0000_0002;
/// The new type. Its array row is not stored, and its leaf path is above the limit.
const LONG_ARRAY: &str = "ARRAY[1..2] OF ST_Long@1";
/// The previous preview type of the form.
const PREVIOUS: &str = "ARRAY[1..4] OF INT";

/// Seed a struct of `M7` on the S7-300 with one member and return its identifier.
fn seed_struct(world: &World, (id, name): (u128, &str), member: (String, PlcTypeId)) -> PlcTypeId {
    let row = PlcType::try_from(PlcTypeRecord {
        id: PlcTypeId::from(Uuid::from_u128(id)),
        machine: Some(world.ids.m7),
        platforms: BTreeSet::from([PlcPlatform::S7_300]),
        shape: RecordShape::Struct {
            name: TypeName::parse(name).unwrap(),
            revision: 1,
            supersedes: None,
            members: vec![TypeMember {
                name: MemberName::parse(&member.0).unwrap(),
                type_id: member.1,
            }],
        },
    })
    .unwrap();
    world.fixture.store.seed_type(&row);
    row.id()
}

/// Seed `ST_Long@1` on `M7`. `ARRAY[1..2] OF ST_Long@1` has a leaf path of 129 bytes.
fn seed_long_struct(world: &World) {
    let int = seed_type_id(Primitive::Int, None).unwrap();
    let inner = seed_struct(
        world,
        (INNER_ID, "ST_LongInner"),
        ("n".repeat(INNER_MEMBER_LEN), int),
    );
    seed_struct(
        world,
        (OUTER_ID, "ST_Long"),
        ("m".repeat(OUTER_MEMBER_LEN), inner),
    );
}

/// Return the markup of the input `name` of `body`, from its `<input` to the next `>`.
fn input_of(body: &str, name: &str) -> String {
    let marker = format!("name=\"{name}\"");
    let (before, after) = body.split_once(&marker).unwrap();
    let head = before.rsplit("<input").next().unwrap();
    let tail = after.split('>').next().unwrap();
    format!("<input{head}{marker}{tail}>")
}

/// Return the content of the element `<div class="field-error" id="type-error">`, up to its end tag.
fn type_error_element(body: &str) -> &str {
    let (_, after) = body
        .split_once("<div class=\"field-error\" id=\"type-error\">")
        .unwrap();
    after.split_once("</div>").unwrap().0
}

/// Count the leaf rows of the grid: the inputs named `value`, `value[..]`, or `value.`.
fn leaf_row_count(body: &str) -> usize {
    body.split("name=\"value")
        .skip(1)
        .filter(|rest| rest.starts_with(['"', '[', '.']))
        .count()
}

/// Assert the code `E-PLT-018` inside the line under the input `type`, and the link to that input.
fn assert_type_line(body: &str) {
    let line = type_error_element(body);
    assert!(
        line.contains("<span class=\"field-error-code\">E-PLT-018</span>"),
        "{line}"
    );
    assert!(body.contains("href=\"#type\""), "{body}");
}

#[tokio::test]
async fn preview_leaf_path_a_new_array_row_without_a_previous_type_gives_the_line_and_no_leaf_rows()
{
    let world = recipe_world();
    seed_long_struct(&world);
    let before = world.fixture.snapshot();
    let pairs = changed(
        &INT_FIELDS,
        &[
            ("type", Some(LONG_ARRAY)),
            ("value_type", None),
            ("value", None),
            ("fields", Some("1")),
        ],
    );

    let reply = post_htmx(&world, ADD, &pairs).await;

    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-PLT-018");
    assert_type_line(&reply.body);
    assert_eq!(leaf_row_count(&reply.body), 0, "{}", reply.body);
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn preview_leaf_path_a_new_array_row_keeps_the_previous_grid_and_its_sent_texts() {
    let world = recipe_world();
    seed_long_struct(&world);
    let before = world.fixture.snapshot();
    let pairs = changed(
        &INT_FIELDS,
        &[
            ("type", Some(LONG_ARRAY)),
            ("value_type", Some(PREVIOUS)),
            ("value", None),
            ("value[1]", Some("41")),
            ("value[2]", Some("42")),
            ("value[3]", Some("43")),
            ("value[4]", Some("44")),
            ("fields", Some("1")),
        ],
    );

    let reply = post_htmx(&world, ADD, &pairs).await;

    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-PLT-018");
    assert_type_line(&reply.body);
    for (index, text) in [(1, "41"), (2, "42"), (3, "43"), (4, "44")] {
        let input = input_of(&reply.body, &format!("value[{index}]"));
        let want = format!("value=\"{text}\"");
        assert!(input.contains(&want), "[{index}]: {input}");
    }
    assert!(!reply.body.contains("name=\"value[5]\""), "{}", reply.body);
    let hidden = input_of(&reply.body, "value_type");
    assert!(hidden.contains(PREVIOUS), "{hidden}");
    assert_eq!(world.fixture.snapshot(), before);
}
