use axum::http::StatusCode;

use super::add_tests::{M7_ID_FIELD, M31_ID_FIELD, OOB_FORM_TAG, ROUTE, htmx_post};
use super::test_world::{M7_ID_TEXT, assert_hidden_machine_id, world};
use crate::i18n::Lang;
use crate::pages::test_helpers::assert_htmx_error;
use crate::test_support::text;

/// ADR-0239 (n): a missing or malformed `machine_id` gives one `E-WEB-008` line and adds nothing.
#[tokio::test]
async fn units_add_refuses_a_missing_or_malformed_machine_id_and_adds_nothing() {
    let world = world();
    let before = world.audit_count();
    let label = text(Lang::En, "field-machine-id");
    let reason = text(Lang::En, "reason-reload");
    for (what, body) in [
        ("missing", "parent_path=U1.2&segment=5&name=Added"),
        (
            "malformed",
            "parent_path=U1.2&segment=5&name=Added&machine_id=abc",
        ),
    ] {
        let reply = htmx_post(&world, ROUTE, body).await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
        assert!(reply.body.contains(&label), "{what}: {}", reply.body);
        assert!(reply.body.contains(&reason), "{what}: {}", reply.body);
        assert!(
            !reply.body.contains("id=\"unit-add-form\""),
            "{what}: no form in the answer: {}",
            reply.body
        );
    }
    assert_eq!(world.audit_count(), before);
}

// --- The hidden field machine_id (ADR-0239 (a), task 8.2) ----------------------------------------

#[tokio::test]
async fn units_add_refused_form_holds_the_sent_machine_id() {
    let world = world();
    let reply = htmx_post(
        &world,
        ROUTE,
        &format!("{M7_ID_FIELD}&parent_path=&segment=%3Cb%3E&name=A"),
    )
    .await;
    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-PLT-017");
    let form = reply.body.split(OOB_FORM_TAG).nth(1).unwrap();
    assert_hidden_machine_id(form.split("</form>").next().unwrap(), M7_ID_TEXT);
}

/// ADR-0239 (d): a form with bad fields and the id of another machine gets `409 E-PLT-059` and no
/// form. The first form query compares the id before the route reads a field.
#[tokio::test]
async fn units_add_refused_form_with_bad_fields_and_another_machine_id_gives_409_and_no_form() {
    let world = world();
    let before = world.audit_count();
    let reply = htmx_post(
        &world,
        ROUTE,
        &format!("{M31_ID_FIELD}&parent_path=&segment=%3Cb%3E&name=A"),
    )
    .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-059");
    assert!(!reply.body.contains(OOB_FORM_TAG), "{}", reply.body);
    assert!(
        !reply.body.contains("id=\"unit-add-form\""),
        "{}",
        reply.body
    );
    assert_eq!(world.audit_count(), before);
}

#[tokio::test]
async fn units_add_renewed_form_holds_the_machine_id_that_the_post_checked() {
    let world = world();
    let reply = htmx_post(
        &world,
        ROUTE,
        &format!("{M7_ID_FIELD}&parent_path=U1.2&segment=5&name=Added"),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let (_before, rest) = reply
        .body
        .split_once("<div id=\"unit-form\" hx-swap-oob=\"innerHTML\">")
        .unwrap();
    assert_hidden_machine_id(rest.split("</form>").next().unwrap(), M7_ID_TEXT);
}
