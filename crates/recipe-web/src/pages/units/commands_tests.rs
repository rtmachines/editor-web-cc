//! Tests of `POST .../units/{path}/rename` and `POST .../units/{path}/archive` (task 9.3, specs
//! "Unit page" and "Plant forms without user data in an hx attribute").

use axum::http::StatusCode;

use super::test_world::{seed_approved_use, world};
use crate::i18n::Lang;
use crate::pages::draft_reply::refusal_tests::assert_operator_refused;
use crate::pages::test_helpers::{assert_clean_html, assert_htmx_error, summary_lines};
use crate::test_support::plant::{ENGLISH, HTMX, cookie_of, main_of, text_with};
use crate::test_support::{icon_tag, post_fields, text};

/// The rename route of the unit `U1.2` of `M7`.
const RENAME: &str = "/machines/M7/units/U1.2/rename";
/// The field of the id of the seeded machine `M7` (ADR-0239 (a)).
const M7_ID_FIELD: &str = "machine_id=73570001-0000-0000-0000-000000000007";
/// The same field for the archived machine `M31` of the units test world.
const M31_ID_FIELD: &str = "machine_id=73570020-0000-0000-0000-00000000001f";
/// The archive route of the unit `U1.2` of `M7`.
const ARCHIVE: &str = "/machines/M7/units/U1.2/archive";
/// The opening tag of the rename form when an answer swaps it out of band (ADR-0041 (e)).
const OOB_RENAME_TAG: &str = "<form id=\"unit-rename-form\" method=\"post\" action=\"/machines/M7/units/U1.2/rename\" hx-boost=\"true\" hx-target=\"#unit-name\" hx-swap=\"innerHTML\" hx-push-url=\"false\" hx-sync=\"closest form:drop\" hx-swap-oob=\"true\">";

/// Assert that the rename form `after_tag` (the text after its opening tag) holds the hidden
/// field with the machine id `id` once, inside the form (ADR-0239 (a)).
fn assert_hidden_machine_id(after_tag: &str, id: &str) {
    let form = after_tag.split("</form>").next().unwrap();
    let field = format!("<input type=\"hidden\" name=\"machine_id\" value=\"{id}\">");
    assert_eq!(form.matches(&field).count(), 1, "{form}");
}

/// The id of `M7` as text.
const M7_ID_TEXT: &str = "73570001-0000-0000-0000-000000000007";
/// The id of `M31` as text.
const M31_ID_TEXT: &str = "73570020-0000-0000-0000-00000000001f";

/// The body of a rename of a unit of `M7` with the sent `name` and the id of `M7`.
fn rename_body(name: &str) -> String {
    format!("name={name}&{M7_ID_FIELD}")
}

/// ADR-0041 (h): a success swaps the rename form out of band with the saved name and no line.
#[tokio::test]
async fn units_rename_by_htmx_swaps_the_clean_form_with_the_saved_name() {
    let world = world();
    let reply = world
        .post(&world.engineer, RENAME, &rename_body("Press+infeed"), true)
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let form = reply.body.split(OOB_RENAME_TAG).nth(1).unwrap();
    assert_hidden_machine_id(form, M7_ID_TEXT);
    assert!(form.contains("value=\"Press infeed\""), "{form}");
    assert!(form.contains("id=\"unit-rename-submit\""), "{form}");
    for mark in ["aria-invalid", "field-error"] {
        assert!(!form.contains(mark), "{mark}: {form}");
    }
    assert_clean_html(&reply.body);
}

/// Spec "Every field error at once": a bad name swaps the form with the sent text and its line.
#[tokio::test]
async fn units_rename_with_a_bad_name_swaps_the_form_with_the_sent_text_and_a_line() {
    let world = world();
    let before = world.audit_count();
    let reply = world
        .post(&world.engineer, RENAME, &rename_body("+"), true)
        .await;
    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    assert_eq!(reply.header("hx-push-url"), "false");
    assert!(reply.body.contains("Errors: 1."), "{}", reply.body);
    let form = reply.body.split(OOB_RENAME_TAG).nth(1).unwrap();
    assert_hidden_machine_id(form, M7_ID_TEXT);
    assert!(form.contains("value=\" \""), "{form}");
    assert!(form.contains("aria-invalid=\"true\""), "{form}");
    assert!(
        form.contains("<div class=\"field-error\" id=\"unit_name-error\">"),
        "{form}"
    );
    assert_eq!(world.audit_count(), before);
}

// --- Rename: success ----------------------------------------------------------------------------

#[tokio::test]
async fn units_rename_with_htmx_answers_the_new_name_the_toast_and_the_empty_error_panel() {
    let world = world();
    for lang in [Lang::En, Lang::Pl] {
        let headers = [cookie_of(lang), HTMX];
        let reply = post_fields(
            &world.fixture.router(),
            RENAME,
            Some(&world.engineer),
            &headers,
            &rename_body("Press+infeed"),
        )
        .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        assert!(
            reply.body.starts_with("Press infeed<div id=\"toast\""),
            "{}",
            reply.body
        );
        let toast = format!(
            "<div id=\"toast\" hx-swap-oob=\"innerHTML\"><div class=\"toast\">{}",
            icon_tag("alert-success")
        );
        assert!(reply.body.contains(&toast), "{lang}: {}", reply.body);
        let sentence = text_with(lang, "unit-renamed", "path", "U1.2");
        assert!(
            reply.body.contains(&format!("<span>{sentence}</span>")),
            "{lang}"
        );
        assert!(
            reply
                .body
                .contains("<div id=\"error-panel\" hx-swap-oob=\"innerHTML\"></div>"),
            "{lang}: {}",
            reply.body
        );
        assert_clean_html(&reply.body);
    }
}

#[tokio::test]
async fn units_rename_escapes_the_new_name_in_the_fragment() {
    let world = world();
    let body = rename_body("%3Cb%3Ex%3C%2Fb%3E");
    let reply = world.post(&world.engineer, RENAME, &body, true).await;
    assert!(
        reply.body.starts_with("&#60;b&#62;x&#60;/b&#62;"),
        "{}",
        reply.body
    );
    assert!(!reply.body.contains("<b>x</b>"));
}

#[tokio::test]
async fn units_rename_without_htmx_redirects_to_the_unit_page_and_the_name_changes() {
    let world = world();
    let before = world.audit_count();
    let reply = world
        .post(&world.admin, RENAME, &rename_body("Renamed"), false)
        .await;
    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(reply.header("location"), "/machines/M7/units/U1.2");
    assert_eq!(world.audit_count(), before.checked_add(1).unwrap());
    let page = world
        .get_en(&world.engineer, "/machines/M7/units/U1.2")
        .await;
    assert!(
        page.body.contains("<span id=\"unit-name\">Renamed</span>"),
        "{}",
        page.body
    );
}

// --- Rename: errors -----------------------------------------------------------------------------

#[tokio::test]
async fn units_rename_of_an_archived_unit_gives_409_e_plt_009() {
    let world = world();
    let reply = world
        .post(
            &world.engineer,
            "/machines/M31/units/U2/rename",
            &format!("name=A&{M31_ID_FIELD}"),
            true,
        )
        .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-009");
}

/// K12, ADR-0041 (e): a refused rename swaps the form with the sent name and no stale line.
#[tokio::test]
async fn units_rename_refused_by_the_use_case_swaps_the_form_without_a_line() {
    let world = world();
    let reply = world
        .post(
            &world.engineer,
            "/machines/M31/units/U2/rename",
            &format!("name=Kept&{M31_ID_FIELD}"),
            true,
        )
        .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-009");
    assert!(reply.body.contains("Errors: 1."), "{}", reply.body);
    let (_before, rest) = reply
        .body
        .split_once("<form id=\"unit-rename-form\"")
        .unwrap();
    let (tag, form) = rest.split_once('>').unwrap();
    assert!(tag.contains("hx-swap-oob=\"true\""), "{tag}");
    assert_hidden_machine_id(form, M31_ID_TEXT);
    assert!(form.contains("value=\"Kept\""), "{form}");
    for mark in ["aria-invalid", "field-error"] {
        assert!(!form.contains(mark), "{mark}: {form}");
    }
}

/// K13, ADR-0013: an Operator with a bad field gets `403 E-WEB-002` and no form.
#[tokio::test]
async fn units_rename_of_an_operator_with_a_bad_field_gives_e_web_002_and_no_form() {
    let world = world();
    for name_part in ["name=+", "name=A&extra=1"] {
        let body = format!("{name_part}&{M7_ID_FIELD}");
        assert_operator_refused(&world, RENAME, &body).await;
    }
}

#[tokio::test]
async fn units_rename_gives_the_code_of_each_bad_path_value() {
    let world = world();
    let cases = [
        (
            "/machines/M7/units/U1.9/rename",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
        (
            "/machines/M99/units/U1/rename",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
        (
            "/machines/M12/units/U1/rename",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
        (
            "/machines/X7/units/U1/rename",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
        (
            "/machines/M7/units/X/rename",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-017",
        ),
        (
            "/machines/M7/units/U1.2.4.5.6.7/rename",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-002",
        ),
    ];
    for (path, status, code) in cases {
        let reply = world
            .post(&world.engineer, path, &rename_body("A"), true)
            .await;
        assert_htmx_error(&reply, status, code);
    }
}

/// ADR-0239 (n): a missing or malformed `machine_id` gives one line and no form, and changes nothing.
#[tokio::test]
async fn units_rename_refuses_a_missing_or_malformed_machine_id_and_changes_nothing() {
    let world = world();
    let before = world.audit_count();
    let label = text(Lang::En, "field-machine-id");
    let reason = text(Lang::En, "reason-reload");
    for (what, body) in [
        ("missing", "name=Renamed"),
        ("malformed", "name=Renamed&machine_id=abc"),
    ] {
        let reply = world.post(&world.engineer, RENAME, body, true).await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
        assert!(reply.body.contains(&label), "{what}: {}", reply.body);
        assert!(reply.body.contains(&reason), "{what}: {}", reply.body);
        assert!(
            !reply.body.contains(OOB_RENAME_TAG),
            "{what}: no form in the answer: {}",
            reply.body
        );
    }
    assert_eq!(world.audit_count(), before);
}

/// ADR-0239 (b): the id of another machine gives `409 E-PLT-059` and changes nothing.
#[tokio::test]
async fn units_rename_with_the_id_of_another_machine_changes_nothing() {
    let world = world();
    let before = world.audit_count();
    let body = "name=Renamed&machine_id=73570001-0000-0000-0000-000000000008";
    let reply = world.post(&world.engineer, RENAME, body, true).await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-059");
    assert_eq!(world.audit_count(), before);
}

#[tokio::test]
async fn units_rename_names_the_field_of_a_bad_name_and_changes_nothing() {
    let world = world();
    let before = world.audit_count();
    for name in ["+", "%01"] {
        let reply = world
            .post(&world.engineer, RENAME, &rename_body(name), true)
            .await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
        assert!(
            reply.body.contains(&text(Lang::En, "field-unit-name")),
            "{name}"
        );
        assert!(reply.body.contains("href=\"#unit_name\""), "{name}");
        assert!(
            reply.body.contains(&text(Lang::En, "reason-name")),
            "{name}"
        );
    }
    assert_eq!(world.audit_count(), before);
}

#[tokio::test]
async fn units_rename_rejects_a_missing_or_an_unknown_field_and_an_operator() {
    let world = world();
    for part in ["", "name=A&extra=1", "other=A"] {
        let body = format!("{part}&{M7_ID_FIELD}");
        let reply = world.post(&world.engineer, RENAME, &body, true).await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    }
    let before = world.audit_count();
    let reply = world
        .post(&world.operator, RENAME, &rename_body("A"), true)
        .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN, "{}", reply.body);
    assert!(reply.body.contains("E-WEB-002"));
    assert_eq!(world.audit_count(), before);
}

// --- Archive: success ---------------------------------------------------------------------------

#[tokio::test]
async fn units_archive_redirects_to_the_machine_page_with_the_path_and_shows_the_message() {
    for htmx in [false, true] {
        let world = world();
        let reply = world
            .post(&world.engineer, ARCHIVE, M7_ID_FIELD, htmx)
            .await;
        assert_eq!(
            reply.status,
            StatusCode::SEE_OTHER,
            "{htmx}: {}",
            reply.body
        );
        assert_eq!(reply.header("location"), "/machines/M7?archived=U1.2");
    }
    let world = world();
    let reply = world
        .post(&world.engineer, ARCHIVE, M7_ID_FIELD, false)
        .await;
    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    let page = world
        .get_en(&world.engineer, "/machines/M7?archived=U1.2")
        .await;
    assert!(
        page.body
            .contains("<span>Unit U1.2 and its sub-units are archived.</span>"),
        "{}",
        page.body
    );
}

#[tokio::test]
async fn units_archive_archives_the_sub_units_and_the_audit_log_holds_one_entry_for_each() {
    let world = world();
    let before = world.audit_count();
    let reply = world.post(&world.admin, ARCHIVE, M7_ID_FIELD, false).await;
    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(
        world.audit_count(),
        before.checked_add(16).unwrap(),
        "U1.2 and 15 below it"
    );
    let page = world
        .get_en(&world.engineer, "/machines/M7/units/U1.2")
        .await;
    assert!(
        page.body.contains("badge-retired"),
        "{}",
        main_of(&page.body)
    );
    let tree = world
        .get(&world.engineer, "/machines/M7/units", &[ENGLISH, HTMX])
        .await;
    assert!(!tree.body.contains("href=\"/machines/M7/units/U1.2\""));
    assert!(!tree.body.contains("href=\"/machines/M7/units/U1.2.4.5.6\""));
}

#[tokio::test]
async fn units_archive_accepts_the_token_field() {
    let world = world();
    let body = format!("csrf_token={}&{M7_ID_FIELD}", world.engineer.csrf);
    let reply = world.post(&world.engineer, ARCHIVE, &body, false).await;
    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
}

// --- Archive: errors ----------------------------------------------------------------------------

#[tokio::test]
async fn units_archive_of_the_last_main_unit_gives_409_e_plt_008() {
    let world = world();
    let reply = world
        .post(
            &world.engineer,
            "/machines/M31/units/U1/archive",
            M31_ID_FIELD,
            true,
        )
        .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-008");
}

#[tokio::test]
async fn units_archive_of_an_archived_unit_gives_409_e_plt_009() {
    let world = world();
    let reply = world
        .post(
            &world.engineer,
            "/machines/M31/units/U2/archive",
            M31_ID_FIELD,
            true,
        )
        .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-009");
}

#[tokio::test]
async fn units_archive_of_a_unit_that_a_draft_uses_gives_409_e_plt_012() {
    let world = world();
    let before = world.audit_count();
    let reply = world
        .post(
            &world.engineer,
            "/machines/M7/units/U1/archive",
            M7_ID_FIELD,
            true,
        )
        .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-012");
    assert!(reply.body.contains("R-100"), "{}", reply.body);
    assert_eq!(world.audit_count(), before);
}

#[tokio::test]
async fn units_archive_of_a_unit_that_an_approved_version_uses_gives_409_e_plt_014() {
    let world = world();
    seed_approved_use(&world.fixture, "U1.3");
    let reply = world
        .post(
            &world.engineer,
            "/machines/M7/units/U1.3/archive",
            M7_ID_FIELD,
            true,
        )
        .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-014");
}

#[tokio::test]
async fn units_archive_gives_the_code_of_each_bad_path_value() {
    let world = world();
    let cases = [
        (
            "/machines/M7/units/U1.9/archive",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
        (
            "/machines/M99/units/U1/archive",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
        (
            "/machines/X7/units/U1/archive",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
        (
            "/machines/M7/units/X/archive",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-017",
        ),
        (
            "/machines/M7/units/U1.2.4.5.6.7/archive",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-002",
        ),
    ];
    for (path, status, code) in cases {
        let reply = world.post(&world.engineer, path, M7_ID_FIELD, true).await;
        assert_htmx_error(&reply, status, code);
    }
}

#[tokio::test]
async fn units_archive_rejects_an_unknown_field_and_an_operator_and_archives_nothing() {
    let world = world();
    let body = format!("{M7_ID_FIELD}&extra=1");
    let reply = world.post(&world.engineer, ARCHIVE, &body, true).await;
    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    let before = world.audit_count();
    let reply = world
        .post(&world.operator, ARCHIVE, M7_ID_FIELD, true)
        .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN, "{}", reply.body);
    assert!(reply.body.contains("E-WEB-002"));
    assert_eq!(world.audit_count(), before);
}

/// ADR-0239 (n): a missing or malformed `machine_id` gives one line and the unit stays live.
#[tokio::test]
async fn units_archive_refuses_a_missing_or_malformed_machine_id_and_archives_nothing() {
    let world = world();
    let before = world.audit_count();
    let label = text(Lang::En, "field-machine-id");
    let reason = text(Lang::En, "reason-reload");
    for (what, body) in [("missing", ""), ("malformed", "machine_id=abc")] {
        let reply = world.post(&world.engineer, ARCHIVE, body, true).await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
        assert_eq!(summary_lines(&reply.body), 1, "{what}: {}", reply.body);
        assert!(reply.body.contains(&label), "{what}: {}", reply.body);
        assert!(reply.body.contains(&reason), "{what}: {}", reply.body);
    }
    assert_eq!(world.audit_count(), before);
}

/// ADR-0239 (b): the id of another machine gives `409 E-PLT-059` and the unit stays live.
#[tokio::test]
async fn units_archive_with_the_id_of_another_machine_archives_nothing() {
    let world = world();
    let before = world.audit_count();
    let body = "machine_id=73570001-0000-0000-0000-000000000008";
    let reply = world.post(&world.engineer, ARCHIVE, body, true).await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-059");
    assert_eq!(world.audit_count(), before);
}

/// ADR-0239 (c): a role without `UnitManage` gets `403 E-WEB-002` before the field check.
#[tokio::test]
async fn units_archive_of_an_operator_without_machine_id_gives_e_web_002_not_422() {
    let world = world();
    for body in ["", "machine_id=abc", "extra=1"] {
        assert_operator_refused(&world, ARCHIVE, body).await;
    }
}
