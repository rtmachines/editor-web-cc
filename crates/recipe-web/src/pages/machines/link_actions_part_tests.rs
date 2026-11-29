//! Tests of the action part of the link panel on the machine page (task 7.18 of `machine-link`,
//! design D10, ADR-0227 (bl), `design-system.md` section 10.15).
//!
//! The part `#machine-link-actions` holds the cancel form of an effective `pending` request and the
//! release form of an effective `unknown` request. It stands outside the polled status part. The
//! routes of the forms are task 7.19, so these tests only read the markup.

use std::path::Path;

use axum::http::StatusCode;
use recipe_app::machine_link::LinkRequest;
use recipe_app::ports::LoadRequestRow;
use recipe_domain::machine_link::{EffectiveLoadRequestState, LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineCode;
use recipe_domain::recipe::ReferenceNumber;
use uuid::Uuid;

use super::link_actions::{ActionRights, LinkActions};
use super::machine_link_panel_tests::{at, request, unknown_request};
use crate::i18n::{Bundles, Lang};
use crate::pages::test_helpers::{Tag, assert_clean_html, tags};
use crate::pages::texts::Texts;
use crate::test_support::plant::{HTMX, M7_ID, M12_ID, World, cookie_of, main_of, world};
use crate::test_support::text;

/// The start of the action part.
const ACTIONS_START: &str = "<div id=\"machine-link-actions\"";
/// The id of the pending request of `pending_request`.
const PENDING_ID: u128 = 8;
/// The id of the request of `unknown_request`.
const UNKNOWN_ID: u128 = 5;
/// The two headers of a poll of the status part.
const POLL: [(&str, &str); 2] = [HTMX, ("hx-target", "machine-link-panel")];

/// Return a `pending` request of `M7` that the adapter may still claim.
fn pending_request() -> LoadRequestRow {
    LoadRequestRow {
        claim_deadline: at(60),
        requested_at: at(-1),
        ..request(PENDING_ID, LoadRequestState::Pending)
    }
}

/// Return a `claimed` request of `M7` whose result deadline has not passed.
fn running_request() -> LoadRequestRow {
    LoadRequestRow {
        result_deadline: Some(at(100)),
        ..unknown_request()
    }
}

/// Return the markup of the action part of `main`, from its start tag to the next heading.
///
/// The part holds no `h2`, and the unit heading follows it.
fn actions_in(main: &str) -> &str {
    let (_before, rest) = main
        .split_once(ACTIONS_START)
        .expect("the page holds the action part");
    rest.split("<h2>").next().unwrap()
}

/// Send `GET /machines/M7` as an Operator in `lang` and return the action part, with its start.
async fn actions_of_m7(world: &World, lang: Lang) -> String {
    let reply = world
        .get(&world.operator, "/machines/M7", &[cookie_of(lang)])
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_clean_html(&reply.body);
    format!("{ACTIONS_START}{}", actions_in(main_of(&reply.body)))
}

/// Return the forms of `part`.
fn forms(part: &str) -> Vec<Tag> {
    tags(part)
        .into_iter()
        .filter(|tag| tag.name == "form" && !tag.closing)
        .collect()
}

/// Return the path of the form of the request `number` with the last segment `verb`.
fn route(number: u128, verb: &str) -> String {
    let id = LoadRequestId::from(Uuid::from_u128(number));
    format!("/machines/M7/load-requests/{id}/{verb}")
}

/// Assert the literal attributes of a form of the action part (ADR-0049, ADR-0227 (bl)).
fn assert_literals(form: &Tag, part: &str) {
    for (name, value) in [
        ("method", "post"),
        ("hx-boost", "true"),
        ("hx-target", "#machine-link-actions"),
        ("hx-swap", "outerHTML"),
        ("hx-push-url", "false"),
        ("hx-sync", "closest form:drop"),
    ] {
        assert_eq!(form.attribute(name), Some(value), "{name}: {part}");
    }
    assert!(form.attribute("hx-disabled-elt").is_none(), "{part}");
}

/// Return the input tag that holds the field `name` of `part`.
fn input_named<'a>(inputs: &'a [Tag], name: &str) -> Option<&'a Tag> {
    inputs
        .iter()
        .find(|tag| tag.name == "input" && tag.attribute("name") == Some(name))
}

// --- Spec "Cancel form of a pending load request" ------------------------------------------------

#[tokio::test]
async fn link_actions_part_holds_the_cancel_form_of_a_pending_request() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    for lang in [Lang::En, Lang::Pl] {
        let part = actions_of_m7(&world, lang).await;
        let found = forms(&part);
        assert_eq!(found.len(), 1, "{part}");
        let form = found.first().unwrap();
        assert_eq!(
            form.attribute("action"),
            Some(route(PENDING_ID, "cancel").as_str()),
            "{part}"
        );
        assert_literals(form, &part);
        let all = tags(&part);
        let csrf = input_named(&all, "csrf_token").unwrap();
        assert_eq!(csrf.attribute("type"), Some("hidden"));
        assert_eq!(csrf.attribute("value"), Some(world.operator.csrf.as_str()));
        assert!(!part.contains("/release"), "{part}");
        assert!(!part.contains("row_version"), "{part}");
        assert!(
            part.contains(&text(lang, "load-cancel-summary")),
            "{lang}: {part}"
        );
    }
}

#[tokio::test]
async fn link_actions_part_cancel_form_is_a_danger_disclosure_with_a_named_notice() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    for lang in [Lang::En, Lang::Pl] {
        let part = actions_of_m7(&world, lang).await;
        let all = tags(&part);
        let details = all.iter().position(|tag| tag.name == "details").unwrap();
        let form = all.iter().position(|tag| tag.name == "form").unwrap();
        assert!(
            details < form,
            "the form stands inside the disclosure: {part}"
        );
        assert_eq!(all.get(details).unwrap().attribute("class"), Some("danger"));
        assert!(part.contains("<summary>"), "{part}");
        let button = all.iter().find(|tag| tag.name == "button").unwrap();
        assert_eq!(button.attribute("type"), Some("submit"));
        assert_eq!(button.attribute("class"), Some("btn-danger"));
        assert_eq!(
            button.attribute("aria-describedby"),
            Some("danger-notice-cancel")
        );
        assert!(part.contains("id=\"danger-notice-cancel\""), "{part}");
        let label = text(lang, "link-version-label");
        let button_text = part
            .split("<button")
            .nth(1)
            .and_then(|rest| rest.split_once('>'))
            .and_then(|(_attributes, rest)| rest.split("</button>").next())
            .unwrap();
        assert!(button_text.contains("R-100"), "{button_text}");
        assert!(button_text.contains(&label), "{button_text}");
        assert!(button_text.contains('2'), "{button_text}");
    }
}

// --- Spec "Release form of a load request with an unknown result" --------------------------------

#[tokio::test]
async fn link_actions_part_holds_the_release_form_of_an_unknown_request() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());
    for lang in [Lang::En, Lang::Pl] {
        let part = actions_of_m7(&world, lang).await;
        let found = forms(&part);
        assert_eq!(found.len(), 1, "{part}");
        let form = found.first().unwrap();
        assert_eq!(
            form.attribute("action"),
            Some(route(UNKNOWN_ID, "release").as_str()),
            "{part}"
        );
        assert_literals(form, &part);
        assert!(!part.contains("/cancel"), "{part}");
        let all = tags(&part);
        let csrf = input_named(&all, "csrf_token").unwrap();
        assert_eq!(csrf.attribute("value"), Some(world.operator.csrf.as_str()));
        assert!(
            part.contains(&text(lang, "load-release-instruction")),
            "{lang}: {part}"
        );
        assert!(
            part.contains(&text(lang, "load-release-summary")),
            "{lang}: {part}"
        );
    }
}

#[tokio::test]
async fn link_actions_part_release_notice_stands_before_the_disclosure() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());
    let part = actions_of_m7(&world, Lang::En).await;
    let notice = part.find("id=\"danger-notice-release\"").unwrap();
    let details = part.find("<details").unwrap();
    let button = part.find("<button").unwrap();
    assert!(notice < details && details < button, "{part}");
    let all = tags(&part);
    let button_tag = all.iter().find(|tag| tag.name == "button").unwrap();
    assert_eq!(button_tag.attribute("class"), Some("btn-danger"));
    assert_eq!(
        button_tag.attribute("aria-describedby"),
        Some("danger-notice-release")
    );
}

// --- An action part that a request has outgrown --------------------------------------------------

#[tokio::test]
async fn link_actions_part_of_a_claimed_request_holds_no_form() {
    let world = world();
    world.fixture.store.seed_load_request(&running_request());
    let part = actions_of_m7(&world, Lang::En).await;
    assert!(forms(&part).is_empty(), "{part}");
    assert!(!part.contains("/release"), "{part}");
}

#[tokio::test]
async fn link_actions_part_of_a_pending_request_holds_no_release_form() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    let part = actions_of_m7(&world, Lang::En).await;
    assert!(!part.contains("/release"), "{part}");
    assert!(!part.contains("danger-notice-release"), "{part}");
}

#[tokio::test]
async fn link_actions_part_stays_on_the_page_without_a_form() {
    let world = world();
    let part = actions_of_m7(&world, Lang::En).await;
    assert!(forms(&part).is_empty(), "{part}");
    assert!(part.starts_with(ACTIONS_START), "{part}");
}

// --- Position: outside the polled status part ----------------------------------------------------

#[tokio::test]
async fn link_actions_part_stands_after_the_status_part_and_outside_it() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    let page = world.get_en(&world.operator, "/machines/M7").await;
    let query = format!("/machines/M7?machine_id={M7_ID}");
    let poll = world
        .get(
            &world.operator,
            &query,
            &[POLL[0], POLL[1], cookie_of(Lang::En)],
        )
        .await;
    let main = main_of(&page.body);
    let (status, rest) = main
        .split_once(poll.body.as_str())
        .expect("the status part");
    let heading = format!("<h2>{}</h2>", text(Lang::En, "link-panel-heading"));
    assert!(status.ends_with(&format!("{heading}\n")), "{status}");
    assert!(rest.trim_start().starts_with(ACTIONS_START), "{rest}");
    assert!(!poll.body.contains("machine-link-actions"), "{}", poll.body);
    assert!(!poll.body.contains("<form"), "{}", poll.body);
}

#[tokio::test]
async fn link_actions_part_is_absent_from_the_page_of_an_archived_machine() {
    let world = world();
    let reply = world
        .get_en(&world.engineer, &format!("/machines/by-id/{M12_ID}"))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert!(
        !reply.body.contains("machine-link-actions"),
        "{}",
        reply.body
    );
    assert!(!reply.body.contains("load-requests"), "{}", reply.body);
}

#[tokio::test]
async fn link_actions_part_hx_attributes_hold_no_user_data() {
    let world = world();
    world.fixture.store.seed_load_request(&pending_request());
    let part = actions_of_m7(&world, Lang::En).await;
    let id = LoadRequestId::from(Uuid::from_u128(PENDING_ID)).to_string();
    for tag in tags(&part) {
        for (name, value) in &tag.attributes {
            if name.starts_with("hx-") {
                let value = value.as_deref().unwrap_or_default();
                for user_data in ["M7", "R-100", id.as_str()] {
                    assert!(!value.contains(user_data), "{name}={value}");
                }
            }
        }
    }
}

// --- Read-only mode and permission ---------------------------------------------------------------

#[tokio::test]
async fn link_actions_part_in_read_only_mode_holds_no_form() {
    for row in [pending_request(), unknown_request()] {
        let world = world();
        world.fixture.store.seed_load_request(&row);
        world.fixture.state.read_only().set(true);
        let part = actions_of_m7(&world, Lang::En).await;
        assert!(forms(&part).is_empty(), "{part}");
        assert!(!part.contains("danger-notice"), "{part}");
    }
}

#[tokio::test]
async fn read_only_machine_page_shows_no_cancel_form_no_release_form_and_no_hint_to_reload_the_page()
 {
    for (row, verb) in [
        (pending_request(), "cancel"),
        (unknown_request(), "release"),
    ] {
        let world = world();
        world.fixture.store.seed_load_request(&row);
        let open = world.get_en(&world.operator, "/machines/M7").await;
        assert!(
            main_of(&open.body).contains(&format!("/{verb}\"")),
            "{}",
            open.body
        );
        world.fixture.state.read_only().set(true);

        let reply = world.get_en(&world.operator, "/machines/M7").await;

        assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
        let main = main_of(&reply.body);
        for needle in [
            "/load-requests/",
            "/cancel\"",
            "/release\"",
            "danger-notice",
        ] {
            assert!(!main.contains(needle), "{needle}: {main}");
        }
        assert!(
            !main.contains(&text(Lang::En, "link-panel-reload-hint")),
            "{main}"
        );
        assert!(!actions_in(main).contains("<form"), "{main}");
    }
}

/// Return the bundles that the unit tests of the builder read.
fn bundles() -> Bundles {
    Bundles::load().unwrap()
}

/// Return the link request `row` as `GetMachineLink` returns it for version 2 of `R-100`.
fn link_request(row: LoadRequestRow, state: EffectiveLoadRequestState) -> LinkRequest {
    LinkRequest {
        request: recipe_app::machine_link::EffectiveLoadRequest { row, state },
        reference: ReferenceNumber::parse("R-100").unwrap(),
        version_number: 2,
    }
}

/// Build the action part for `code` with `rights` and the active request `active`.
fn build(rights: ActionRights, active: Option<&LinkRequest>) -> LinkActions {
    let bundles = bundles();
    let t = Texts::new(&bundles, Lang::En);
    LinkActions::new(
        t,
        MachineCode::parse("M7").unwrap(),
        "token".to_owned(),
        active,
        rights,
    )
}

#[test]
fn link_actions_part_gives_a_person_without_the_permission_no_form() {
    let none = ActionRights {
        cancel: false,
        release: false,
    };
    let pending = link_request(pending_request(), EffectiveLoadRequestState::Pending);
    let unknown = link_request(unknown_request(), EffectiveLoadRequestState::Unknown);
    for active in [&pending, &unknown] {
        let actions = build(none, Some(active));
        assert!(!actions.cancel.is_some());
        assert!(!actions.has_release_form());
    }
}

#[test]
fn link_actions_part_builds_the_form_that_the_effective_state_names() {
    let all = ActionRights {
        cancel: true,
        release: true,
    };
    let rows = [
        (
            EffectiveLoadRequestState::Pending,
            pending_request(),
            true,
            false,
        ),
        (
            EffectiveLoadRequestState::Claimed,
            running_request(),
            false,
            false,
        ),
        (
            EffectiveLoadRequestState::Unknown,
            unknown_request(),
            false,
            true,
        ),
        (
            EffectiveLoadRequestState::Succeeded,
            request(9, LoadRequestState::Succeeded),
            false,
            false,
        ),
        (
            EffectiveLoadRequestState::Failed,
            request(9, LoadRequestState::Failed),
            false,
            false,
        ),
        (
            EffectiveLoadRequestState::Cancelled,
            request(9, LoadRequestState::Cancelled),
            false,
            false,
        ),
        (
            EffectiveLoadRequestState::Expired,
            request(9, LoadRequestState::Expired),
            false,
            false,
        ),
        (
            EffectiveLoadRequestState::Released,
            request(9, LoadRequestState::Released),
            false,
            false,
        ),
    ];
    for (state, row, cancel, release) in rows {
        let actions = build(all, Some(&link_request(row, state)));
        assert_eq!(actions.cancel.is_some(), cancel, "{state:?}");
        assert_eq!(actions.has_release_form(), release, "{state:?}");
    }
    let none = build(all, None);
    assert!(!none.cancel.is_some() && !none.has_release_form());
}

// --- The hint to reload the page -----------------------------------------------------------------

/// Send a poll of `M7` as an Operator in `lang`.
async fn poll_of_m7(world: &World, lang: Lang) -> String {
    let reply = world
        .get(
            &world.operator,
            &format!("/machines/M7?machine_id={M7_ID}"),
            &[POLL[0], POLL[1], cookie_of(lang)],
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_clean_html(&reply.body);
    reply.body
}

#[tokio::test]
async fn link_actions_part_poll_that_shows_unknown_shows_the_hint_to_reload_the_page() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());
    for lang in [Lang::En, Lang::Pl] {
        let body = poll_of_m7(&world, lang).await;
        assert!(body.contains(&text(lang, "load-state-unknown")), "{body}");
        assert!(
            body.contains(&text(lang, "link-panel-reload-hint")),
            "{body}"
        );
        assert!(body.contains("class=\"alert alert-info\""), "{body}");
        assert!(!body.contains("role="), "{body}");
        assert!(!body.contains("<form"), "{body}");
    }
}

#[tokio::test]
async fn link_actions_part_poll_in_read_only_mode_shows_no_hint() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());
    world.fixture.state.read_only().set(true);
    let body = poll_of_m7(&world, Lang::En).await;
    assert!(
        body.contains(&text(Lang::En, "load-state-unknown")),
        "{body}"
    );
    assert!(
        !body.contains(&text(Lang::En, "link-panel-reload-hint")),
        "{body}"
    );
}

#[tokio::test]
async fn link_actions_part_poll_that_shows_another_state_shows_no_hint() {
    for row in [pending_request(), running_request()] {
        let world = world();
        world.fixture.store.seed_load_request(&row);
        let body = poll_of_m7(&world, Lang::En).await;
        assert!(
            !body.contains(&text(Lang::En, "link-panel-reload-hint")),
            "{body}"
        );
    }
}

#[tokio::test]
async fn link_actions_part_page_with_the_release_form_shows_no_hint() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());
    let reply = world.get_en(&world.operator, "/machines/M7").await;
    let main = main_of(&reply.body);
    assert!(main.contains("/release\""), "{main}");
    assert!(
        !main.contains(&text(Lang::En, "link-panel-reload-hint")),
        "{main}"
    );
}

// --- The template --------------------------------------------------------------------------------

/// Return the text of the template `machine-link-actions.html`.
fn template() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/machine-link-actions.html");
    std::fs::read_to_string(&path).expect("the template machine-link-actions.html exists")
}

/// Return the `hx-*` attributes of `html` as pairs of a name and a value.
fn hx_pairs_of(html: &str) -> Vec<(String, String)> {
    html.split(" hx-")
        .skip(1)
        .filter_map(|piece| piece.split_once("=\""))
        .map(|(name, rest)| (name.to_owned(), rest.split_once('"').unwrap().0.to_owned()))
        .collect()
}

#[test]
fn link_actions_part_template_has_the_literals_of_adr_0049_and_adr_0227_on_both_forms() {
    let text = template();
    let forms = text.matches("<form").count();
    assert_eq!(forms, 2, "{text}");
    for literal in [
        "hx-push-url=\"false\"",
        "hx-target=\"#machine-link-actions\"",
        "hx-swap=\"outerHTML\"",
        "hx-sync=\"closest form:drop\"",
        "hx-boost=\"true\"",
    ] {
        assert_eq!(text.matches(literal).count(), forms, "{literal}: {text}");
    }
    assert!(text.contains("id=\"machine-link-actions\""), "{text}");
}

#[test]
fn link_actions_part_template_has_no_hx_disabled_elt() {
    assert!(!template().contains("hx-disabled-elt"));
}

#[test]
fn link_actions_part_template_holds_no_user_data_in_an_hx_attribute() {
    let attributes = hx_pairs_of(&template());
    assert!(attributes.len() >= 10, "{attributes:?}");
    for (name, value) in attributes {
        assert!(!value.contains("{{"), "hx-{name}={value}");
    }
}

#[test]
fn link_actions_part_keys_exist_in_both_bundles_with_a_text_of_their_own() {
    for lang in [Lang::En, Lang::Pl] {
        for key in [
            "link-panel-reload-hint",
            "load-cancel-summary",
            "load-cancel-notice",
            "load-release-summary",
            "load-release-instruction",
        ] {
            let word = text(lang, key);
            assert_ne!(word, key, "{key} is missing in {lang}");
            assert!(!word.is_empty(), "{key} in {lang}");
        }
    }
}
