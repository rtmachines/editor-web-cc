//! Tests of `POST /machines/{code}/units` (task 9.2, specs "Addition of a unit" and "Plant forms
//! without user data in an hx attribute").

use axum::http::StatusCode;
use recipe_app::memory::Fault;

use super::test_world::{M7_ID_TEXT, assert_hidden_machine_id, world};
use crate::i18n::Lang;
use crate::pages::test_helpers::{
    assert_clean_html, assert_htmx_error, assert_no_user_text_in_hx_attributes, hx_pairs,
};
use crate::test_support::plant::{HTMX, World, cookie_of, text_with};
use crate::test_support::{capture_logs, icon_tag, text};

/// The path of the route.
const ROUTE: &str = "/machines/M7/units";
/// The hidden field `machine_id` of the machine `M7` in a form body (ADR-0239 (a)).
const M7_ID_FIELD: &str = "machine_id=73570001-0000-0000-0000-000000000007";
/// The same field for the machine `M31` of the units test world.
const M31_ID_FIELD: &str = "machine_id=73570020-0000-0000-0000-00000000001f";
/// The opening tag of the form of a new unit on the machine page (design D6).
const FORM_TAG: &str = "<form id=\"unit-add-form\" method=\"post\" action=\"/machines/M7/units\" hx-boost=\"true\" hx-target=\"#unit-tree\" hx-swap=\"innerHTML\" hx-push-url=\"false\" hx-sync=\"closest form:drop\">";
/// The opening tag of the same form when an error answer swaps it out of band (ADR-0041 (e)).
const OOB_FORM_TAG: &str = "<form id=\"unit-add-form\" method=\"post\" action=\"/machines/M7/units\" hx-boost=\"true\" hx-target=\"#unit-tree\" hx-swap=\"innerHTML\" hx-push-url=\"false\" hx-sync=\"closest form:drop\" hx-swap-oob=\"true\">";

/// Send an HTMX `POST` as the engineer and return the status and the body.
async fn htmx_post(world: &World, path: &str, body: &str) -> crate::test_support::Reply {
    world.post(&world.engineer, path, body, true).await
}

// --- Success with HTMX --------------------------------------------------------------------------

#[tokio::test]
async fn units_add_answers_the_whole_tree_with_the_new_unit_as_the_focus_unit() {
    let world = world();
    let reply = htmx_post(
        &world,
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2.4.5&segment=7&name=Added",
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.starts_with("<ul class=\"tree\">"),
        "{}",
        reply.body
    );
    let link =
        "<a class=\"target-link\" href=\"/machines/M7/units/U1.2.4.5.7\" autofocus>Added</a>";
    assert!(reply.body.contains(link), "{}", reply.body);
    assert_eq!(
        reply.body.matches("href=\"/machines/M7/units/U").count(),
        65,
        "64 units and the new one"
    );
    assert_eq!(
        reply.body.matches("autofocus").count(),
        1,
        "only the new link takes the focus"
    );
    assert_eq!(
        reply.body.matches(" hidden>").count(),
        4,
        "the ancestors U1.2.4 and U1.2.4.5 are expanded: {}",
        reply.body
    );
}

#[tokio::test]
async fn units_add_puts_the_message_in_the_toast_and_empties_the_error_panel_out_of_band() {
    let world = world();
    for lang in [Lang::En, Lang::Pl] {
        let headers = [cookie_of(lang), HTMX];
        let reply = crate::test_support::post_fields(
            &world.fixture.router(),
            ROUTE,
            Some(&world.engineer),
            &headers,
            &format!(
                "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1&segment={}&name=Added",
                if lang == Lang::En { 5 } else { 6 }
            ),
        )
        .await;
        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        let path = if lang == Lang::En { "U1.5" } else { "U1.6" };
        let sentence = text_with(lang, "unit-added", "path", path);
        let toast = format!(
            "<div id=\"toast\" hx-swap-oob=\"innerHTML\"><div class=\"toast\">{}",
            icon_tag("alert-success")
        );
        assert!(reply.body.contains(&toast), "{lang}: {}", reply.body);
        assert!(
            reply.body.contains(&format!("<span>{sentence}</span>")),
            "{lang}"
        );
        let panel = "<div id=\"error-panel\" hx-swap-oob=\"innerHTML\"></div>";
        assert!(reply.body.contains(panel), "{lang}: {}", reply.body);
    }
}

#[tokio::test]
async fn units_add_renews_the_form_for_the_same_parent_without_autofocus() {
    let world = world();
    let reply = htmx_post(
        &world,
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name=Added",
    )
    .await;
    let (_before, rest) = reply
        .body
        .split_once("<div id=\"unit-form\" hx-swap-oob=\"innerHTML\">")
        .unwrap();
    let form = rest.split("</form>").next().unwrap();
    assert!(rest.starts_with("<h2>New unit under U1.2</h2>"), "{rest}");
    assert!(
        form.contains("<input type=\"hidden\" name=\"parent_path\" value=\"U1.2\">"),
        "{form}"
    );
    let (_pre, segment) = form.split_once("<input id=\"segment\"").unwrap();
    let segment = segment.split('>').next().unwrap();
    assert!(
        segment.contains("value=\"6\""),
        "the next free number: {segment}"
    );
    assert!(!form.contains("autofocus"), "{form}");
    assert!(form.contains("hx-target=\"#unit-tree\""), "{form}");
    let token = format!("value=\"{}\"", world.engineer.csrf);
    assert!(form.contains(&token), "{form}");
}

#[tokio::test]
async fn units_add_of_a_main_unit_renews_the_form_for_a_main_unit() {
    let world = world();
    let reply = htmx_post(
        &world,
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=&segment=2&name=Outfeed",
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        reply.body.contains("<h2>New main unit</h2>"),
        "{}",
        reply.body
    );
    assert!(
        reply
            .body
            .contains("href=\"/machines/M7/units/U2\" autofocus>Outfeed</a>"),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn units_add_answer_hx_attributes_are_literals_and_the_html_is_clean() {
    let world = world();
    let reply = htmx_post(
        &world,
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name=Added",
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let pairs = hx_pairs(&reply.body);
    assert!(pairs.len() >= 7, "{pairs:?}");
    for (name, value) in pairs {
        let known = matches!(
            (name.as_str(), value.as_str()),
            ("hx-swap-oob", "innerHTML")
                | ("hx-boost", "true")
                | ("hx-target", "#unit-tree" | "#unit-form")
                | ("hx-swap", "innerHTML")
                | ("hx-push-url", "false")
                | ("hx-sync", "closest form:drop")
        );
        assert!(known, "{name}={value}");
    }
    for needle in ["M7", "U1.2", "Added"] {
        assert_no_user_text_in_hx_attributes(&reply.body, needle);
    }
    assert_clean_html(&reply.body);
}

#[tokio::test]
async fn units_add_escapes_the_name_in_the_tree_and_in_the_form_of_an_error_answer() {
    let world = world();
    let payload = "<img src=x onerror=alert(1)>";
    let escaped = "&#60;img src=x onerror=alert(1)&#62;";
    let name = "name=%3Cimg+src%3Dx+onerror%3Dalert(1)%3E";
    let reply = htmx_post(
        &world,
        ROUTE,
        &format!(
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.1&segment=9&{name}"
        ),
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(!reply.body.contains(payload), "{}", reply.body);
    assert!(reply.body.contains(escaped), "{}", reply.body);
    assert_clean_html(&reply.body);
    // A bad segment makes the answer swap the form with the sent name in the name input.
    let reply = htmx_post(
        &world,
        ROUTE,
        &format!(
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.1&segment=x&{name}"
        ),
    )
    .await;
    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-PLT-017");
    let form = reply.body.split(OOB_FORM_TAG).nth(1).unwrap();
    assert!(form.contains(&format!("value=\"{escaped}\"")), "{form}");
    assert!(!reply.body.contains(payload), "{}", reply.body);
    assert_clean_html(&reply.body);
}

// --- Success without HTMX -----------------------------------------------------------------------

#[tokio::test]
async fn units_add_without_htmx_redirects_to_the_machine_page_and_the_unit_exists() {
    let world = world();
    let before = world.audit_count();
    let reply = world
        .post(
            &world.admin,
            ROUTE,
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name=Added",
            false,
        )
        .await;
    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    assert_eq!(reply.header("location"), "/machines/M7");
    assert_eq!(world.audit_count(), before.checked_add(1).unwrap());
    let page = world.get_en(&world.engineer, "/machines/M7").await;
    assert!(
        page.body.contains("/machines/M7/units/U1.2.5"),
        "{}",
        page.body
    );
}

#[tokio::test]
async fn add_unit_with_failed_read_after_commit_shows_saved_notice() {
    let world = world();
    let (logs, _guard) = capture_logs();
    let before = world.audit_count();
    world
        .fixture
        .store
        .fail_begin_after_commit(Fault::Unavailable);
    let reply = htmx_post(
        &world,
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name=Added",
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.header("hx-retarget"), "#toast");
    assert_eq!(reply.header("hx-push-url"), "false");
    assert!(
        reply.headers.get("hx-trigger").is_none(),
        "the output of AddUnit holds no row version"
    );
    assert!(
        reply.body.contains(&text(Lang::En, "saved-notice")),
        "{}",
        reply.body
    );
    let panel = "<div id=\"error-panel\" hx-swap-oob=\"innerHTML\"></div>";
    assert!(reply.body.contains(panel), "{}", reply.body);
    assert_eq!(world.audit_count(), before.checked_add(1).unwrap());
    let text = logs.text();
    let warns: Vec<&str> = text.lines().filter(|line| line.contains("WARN")).collect();
    assert_eq!(warns.len(), 1, "{text}");
    assert!(warns[0].contains("error_code=E-DB-005"), "{text}");
}

#[tokio::test]
async fn units_add_accepts_the_token_field_and_an_empty_parent_for_a_main_unit() {
    let world = world();
    let body = format!(
        "machine_id=73570001-0000-0000-0000-000000000007&csrf_token={}&parent_path=&segment=3&name=Third",
        world.engineer.csrf
    );
    let reply = world.post(&world.engineer, ROUTE, &body, false).await;
    assert_eq!(reply.status, StatusCode::SEE_OTHER, "{}", reply.body);
    let page = world.get_en(&world.engineer, "/machines/M7").await;
    assert!(page.body.contains("/machines/M7/units/U3"), "{}", page.body);
}

// --- Errors -------------------------------------------------------------------------------------

#[tokio::test]
async fn units_add_a_sixth_level_gives_422_e_plt_002_and_creates_no_unit() {
    let world = world();
    let before = world.audit_count();
    let reply = htmx_post(&world, ROUTE, "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2.4.5.6&segment=7&name=Deep").await;
    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-PLT-002");
    assert_eq!(world.audit_count(), before);
    assert!(!reply.body.contains("<ul class=\"tree\">"));
}

#[tokio::test]
async fn units_add_gives_the_code_of_each_domain_error() {
    let world = world();
    let cases = [
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.9&segment=1&name=A",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-003",
        ),
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=1&name=A",
            StatusCode::CONFLICT,
            "E-PLT-004",
        ),
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=x&name=A",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-017",
        ),
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=65&name=A",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-017",
        ),
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=X&segment=1&name=A",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-017",
        ),
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2.4.5.6.7&segment=1&name=A",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-002",
        ),
    ];
    for (body, status, code) in cases {
        let reply = htmx_post(&world, ROUTE, body).await;
        assert_htmx_error(&reply, status, code);
    }
}

#[tokio::test]
async fn units_add_under_an_archived_parent_gives_409_e_plt_009() {
    let world = world();
    let reply = htmx_post(
        &world,
        "/machines/M31/units",
        "machine_id=73570020-0000-0000-0000-00000000001f&parent_path=U2&segment=1&name=A",
    )
    .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-009");
}

#[tokio::test]
async fn units_add_for_an_unknown_or_archived_machine_gives_404_e_web_005() {
    let world = world();
    for code in ["M99", "M12", "X7"] {
        let path = format!("/machines/{code}/units");
        let reply = htmx_post(
            &world,
            &path,
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=&segment=2&name=A",
        )
        .await;
        assert_htmx_error(&reply, StatusCode::NOT_FOUND, "E-WEB-005");
    }
}

#[tokio::test]
async fn units_add_names_the_field_of_a_bad_name_and_creates_nothing() {
    let world = world();
    let before = world.audit_count();
    for name in ["+", "%01"] {
        let body = format!(
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name={name}"
        );
        let reply = htmx_post(&world, ROUTE, &body).await;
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

/// Spec "Every field error at once": a bad parent, segment, and name give three summary lines. The
/// form holds a line under the segment and the name only, because the parent has no input.
#[tokio::test]
async fn units_add_lists_every_bad_field_and_swaps_the_form_with_the_sent_texts() {
    let world = world();
    let before = world.audit_count();
    let reply = htmx_post(
        &world,
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=X&segment=%3Cb%3E&name=+",
    )
    .await;
    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-PLT-017");
    assert_eq!(reply.header("hx-push-url"), "false");
    assert!(reply.body.contains("Errors: 3."), "{}", reply.body);
    assert!(reply.body.contains("E-WEB-008"), "{}", reply.body);
    for id in ["segment", "unit_name"] {
        assert!(reply.body.contains(&format!("href=\"#{id}\"")), "{id}");
    }
    assert!(
        !reply.body.contains("href=\"#parent_path\""),
        "the parent has no input to link: {}",
        reply.body
    );
    let form = reply.body.split(OOB_FORM_TAG).nth(1).unwrap();
    assert_eq!(form.matches("aria-invalid=\"true\"").count(), 2, "{form}");
    for id in ["segment", "unit_name"] {
        let line = format!("<div class=\"field-error\" id=\"{id}-error\">");
        assert!(form.contains(&line), "{id}: {form}");
    }
    assert!(
        !form.contains("id=\"parent_path-error\""),
        "the fixed parent has no line under an input: {form}"
    );
    assert!(form.contains("value=\"&#60;b&#62;\""), "{form}");
    assert!(
        form.contains("<button type=\"submit\" id=\"unit-create-submit\""),
        "{form}"
    );
    assert!(
        !form.contains("<h2>"),
        "the heading stays on the page: {form}"
    );
    assert!(!reply.body.contains("autofocus"), "{}", reply.body);
    assert_clean_html(&reply.body);
    assert_eq!(world.audit_count(), before);
}

/// The out-of-band form keeps the chosen parent when only the name is bad.
#[tokio::test]
async fn units_add_keeps_the_chosen_parent_in_the_form_of_an_error_answer() {
    let world = world();
    let reply = htmx_post(
        &world,
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name=+",
    )
    .await;
    assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    let form = reply.body.split(OOB_FORM_TAG).nth(1).unwrap();
    assert!(
        form.contains("<input type=\"hidden\" name=\"parent_path\" value=\"U1.2\">"),
        "{form}"
    );
    assert!(!form.contains("<select"), "{form}");
    assert_eq!(form.matches("aria-invalid=\"true\"").count(), 1, "{form}");
    assert!(form.contains("id=\"unit_name-error\""), "{form}");
}

/// ADR-0041 (h): the form that a success renews holds no error line and no out-of-band swap.
#[tokio::test]
async fn units_add_success_renews_a_clean_form() {
    let world = world();
    let reply = htmx_post(
        &world,
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name=Added",
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    let (_before, rest) = reply
        .body
        .split_once("<div id=\"unit-form\" hx-swap-oob=\"innerHTML\">")
        .unwrap();
    assert!(rest.contains(FORM_TAG), "{rest}");
    for mark in ["aria-invalid", "field-error", "hx-swap-oob=\"true\""] {
        assert!(!rest.contains(mark), "{mark}: {rest}");
    }
}

#[tokio::test]
async fn units_add_rejects_a_missing_or_an_unknown_field() {
    let world = world();
    let bodies = [
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5",
        "machine_id=73570001-0000-0000-0000-000000000007&segment=5&name=A",
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name=A&extra=1",
        "",
    ];
    for body in bodies {
        let reply = htmx_post(&world, ROUTE, body).await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    }
}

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

#[tokio::test]
async fn units_add_is_forbidden_for_an_operator_and_creates_nothing() {
    let world = world();
    let before = world.audit_count();
    let reply = world
        .post(
            &world.operator,
            ROUTE,
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=5&name=A",
            true,
        )
        .await;
    assert_eq!(reply.status, StatusCode::FORBIDDEN, "{}", reply.body);
    assert!(reply.body.contains("E-WEB-002"));
    assert_eq!(world.audit_count(), before);
}

#[tokio::test]
async fn units_add_without_htmx_shows_the_error_as_a_full_page() {
    let world = world();
    let reply = world
        .post(
            &world.engineer,
            ROUTE,
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=1&name=A",
            false,
        )
        .await;
    assert_eq!(reply.status, StatusCode::CONFLICT, "{}", reply.body);
    assert!(reply.body.contains("<html"), "{}", reply.body);
    assert!(reply.body.contains("E-PLT-004"));
}

/// Return the out-of-band form of an error answer and assert its one line under `id`.
fn one_line_under<'a>(reply: &'a crate::test_support::Reply, id: &str, code: &str) -> &'a str {
    let (_before, rest) = reply.body.split_once("<form id=\"unit-add-form\"").unwrap();
    let (tag, form) = rest.split_once('>').unwrap();
    assert!(tag.contains("hx-swap-oob=\"true\""), "{tag}");
    assert_eq!(form.matches("aria-invalid=\"true\"").count(), 1, "{form}");
    assert_eq!(form.matches("class=\"field-error\"").count(), 1, "{form}");
    let line = format!("<div class=\"field-error\" id=\"{id}-error\">");
    let (_input, below) = form.split_once(&line).unwrap();
    assert!(below.contains(code), "{code}: {form}");
    assert!(reply.body.contains("Errors: 1."), "{}", reply.body);
    assert!(reply.body.contains(&format!("href=\"#{id}\"")), "{id}");
    form
}

/// CR-7, ADR-0041 (a): the handler reads the segment with the other fields, under its input.
#[tokio::test]
async fn units_add_puts_a_bad_segment_under_the_segment_input() {
    let world = world();
    let before = world.audit_count();
    let cases = [
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=x&name=A",
            "E-PLT-017",
        ),
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=65&name=A",
            "E-PLT-017",
        ),
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=&segment=1.2&name=A",
            "E-PLT-017",
        ),
        (
            "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2.4.5.6&segment=7&name=A",
            "E-PLT-002",
        ),
    ];
    for (body, code) in cases {
        let reply = htmx_post(&world, ROUTE, body).await;
        assert_htmx_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, code);
        let form = one_line_under(&reply, "segment", code);
        assert!(form.contains("value=\"A\""), "{body}: {form}");
    }
    assert_eq!(world.audit_count(), before);
}

/// K12, ADR-0041 (e): a refused `AddUnit` swaps the form with only its own line under its input.
#[tokio::test]
async fn units_add_puts_the_error_of_the_use_case_under_its_input() {
    let world = world();
    let before = world.audit_count();
    let cases = [(
        ROUTE,
        "machine_id=73570001-0000-0000-0000-000000000007&parent_path=U1.2&segment=1&name=A",
        "segment",
        "E-PLT-004",
    )];
    for (path, body, id, code) in cases {
        let reply = htmx_post(&world, path, body).await;
        assert_eq!(reply.header("hx-retarget"), "#error-panel", "{body}");
        let form = one_line_under(&reply, id, code);
        assert!(form.contains("value=\"1\""), "{body}: {form}");
        assert!(form.contains("value=\"A\""), "{body}: {form}");
        assert_clean_html(&reply.body);
    }
    assert_eq!(world.audit_count(), before);
}

/// Design D3, spec "Parent error without a link": the form has no parent input, so an error of the
/// parent stands in the summary of `#error-panel` without a link. The out-of-band form keeps the
/// sent parent in the hidden field and has no mark and no line for the parent.
#[tokio::test]
async fn units_add_puts_an_error_of_the_parent_in_the_summary_without_a_link() {
    let world = world();
    let before = world.audit_count();
    let cases = [
        // The use case refuses a parent that does not exist.
        (ROUTE, "U9", StatusCode::UNPROCESSABLE_ENTITY, "E-PLT-003"),
        (ROUTE, "U1.9", StatusCode::UNPROCESSABLE_ENTITY, "E-PLT-003"),
        // The use case refuses an archived parent.
        (
            "/machines/M31/units",
            "U2",
            StatusCode::CONFLICT,
            "E-PLT-009",
        ),
        // The handler refuses a malformed parent before the use case runs.
        (
            ROUTE,
            "U1..2",
            StatusCode::UNPROCESSABLE_ENTITY,
            "E-PLT-017",
        ),
    ];
    for (path, parent, status, code) in cases {
        let id = if path == ROUTE {
            M7_ID_FIELD
        } else {
            M31_ID_FIELD
        };
        let body = format!("{id}&parent_path={parent}&segment=1&name=A");
        let reply = htmx_post(&world, path, &body).await;
        assert_htmx_error(&reply, status, code);
        assert_eq!(reply.header("hx-retarget"), "#error-panel", "{body}");
        assert!(reply.body.contains("Errors: 1."), "{body}: {}", reply.body);
        assert!(
            !reply.body.contains("href=\"#parent_path\""),
            "{body}: {}",
            reply.body
        );
        let (summary, form) = reply.body.split_once("<form id=\"unit-add-form\"").unwrap();
        assert!(summary.contains(code), "{body}: {summary}");
        assert!(!summary.contains("target-link"), "{body}: {summary}");
        let hidden = format!("<input type=\"hidden\" name=\"parent_path\" value=\"{parent}\">");
        assert!(form.contains(&hidden), "{body}: {form}");
        assert!(!form.contains("aria-invalid"), "{body}: {form}");
        assert!(!form.contains("field-error"), "{body}: {form}");
        assert_clean_html(&reply.body);
    }
    assert_eq!(world.audit_count(), before);
}

/// Design D3: the parent `U1` has the used segment `1`. The answer is `409 E-PLT-004`. The form of
/// the answer keeps `U1` in the one hidden field and in the text line, and has no parent `select`.
#[tokio::test]
async fn units_add_with_a_used_segment_keeps_the_parent_in_a_hidden_field_and_a_text_line() {
    let world = world();
    let before = world.audit_count();
    let reply = htmx_post(
        &world,
        "/machines/M31/units",
        "machine_id=73570020-0000-0000-0000-00000000001f&parent_path=U1&segment=1&name=A",
    )
    .await;
    assert_htmx_error(&reply, StatusCode::CONFLICT, "E-PLT-004");
    let (_before, rest) = reply.body.split_once("<form id=\"unit-add-form\"").unwrap();
    let (tag, form) = rest.split_once('>').unwrap();
    assert!(tag.contains("hx-swap-oob=\"true\""), "{tag}");
    let hidden = "<input type=\"hidden\" name=\"parent_path\" value=\"U1\">";
    assert_eq!(form.matches("name=\"parent_path\"").count(), 1, "{form}");
    assert!(form.contains(hidden), "{form}");
    let (_head, line) = form
        .split_once("<p class=\"field\" id=\"parent-line\">")
        .unwrap();
    let (line, _tail) = line.split_once("</p>").unwrap();
    assert!(line.contains("<span class=\"data\">U1</span>"), "{line}");
    assert!(!form.contains("<select"), "{form}");
    assert_eq!(world.audit_count(), before);
}

/// Design D3: a plain `POST` without HTMX, the parent `U1`, the free segment `2`, and an empty
/// name. The answer is `422 E-WEB-008` as a full page. The form of the page keeps the parent in
/// the one hidden field and in the text line, and keeps the sent segment. The form of an error
/// answer has no `h2`, because it starts with the `form` tag (design D9).
#[tokio::test]
async fn units_add_without_htmx_keeps_the_parent_in_the_form_of_the_error_page() {
    let world = world();
    let before = world.audit_count();
    let reply = world
        .post(
            &world.engineer,
            "/machines/M31/units",
            "machine_id=73570020-0000-0000-0000-00000000001f&parent_path=U1&segment=2&name=",
            false,
        )
        .await;
    assert_eq!(
        reply.status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "{}",
        reply.body
    );
    assert!(reply.body.contains("E-WEB-008"), "{}", reply.body);
    assert!(reply.body.contains("<main"), "{}", reply.body);
    let (_before, rest) = reply.body.split_once("<form id=\"unit-add-form\"").unwrap();
    let (_tag, form) = rest.split_once('>').unwrap();
    let hidden = "<input type=\"hidden\" name=\"parent_path\" value=\"U1\">";
    assert_eq!(form.matches("name=\"parent_path\"").count(), 1, "{form}");
    assert!(form.contains(hidden), "{form}");
    let (_head, line) = form
        .split_once("<p class=\"field\" id=\"parent-line\">")
        .unwrap();
    let (line, _tail) = line.split_once("</p>").unwrap();
    assert!(line.contains("<span class=\"data\">U1</span>"), "{line}");
    assert!(form.contains("name=\"segment\""), "{form}");
    assert!(form.contains("value=\"2\""), "{form}");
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
