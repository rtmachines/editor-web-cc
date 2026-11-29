//! Tests of the status part of the link panel on the machine page (task 7.12 of `machine-link`,
//! spec "Link panel of the machine page", design D10, ADR-0227 (be) and (bf)).
//!
//! The tests send `GET /machines/M7` and read the element `#machine-link-panel`. They seed the link
//! state with `MachineLinkStore::record` and the load requests with `seed_load_request`.

use axum::http::StatusCode;
use recipe_app::ports::{
    LinkPolicy, LoadRequestRow, LoadResultBody, LoadedRecipe, MachineLinkStore as _, StatusEntry,
    StatusReport, StoredOutcome,
};
use recipe_domain::export::Sha256;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{
    AdapterRunId, LoadFailureReason, LoadRequestId, LoadRequestState, MachineState, ReportSeq,
    VendorCode, WrittenExtent,
};
use recipe_domain::plant::{MachineCode, MachineId};
use recipe_domain::recipe::{RecipeVersionId, ReferenceNumber};
use recipe_domain::timestamp::Timestamp;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::i18n::Lang;
use crate::pages::test_helpers::{Tag, assert_clean_html, tags};
use crate::test_support::plant::{APPROVED_ID, M7_ID, M12_ID, World, cookie_of, main_of, world};
use crate::test_support::{icon_tag, text};

/// The account that sends the seeded reports. The in-memory store checks no user row.
const ADAPTER_NUMBER: u128 = 77;
/// The clock of the fixture starts at this Unix second (`test_support.rs`).
const NOW_SECONDS: i64 = 1_000_000;
/// The value of `ui.link_poll_interval` in seconds (`reliability.md` 7.11).
const POLL_SECONDS_ROW: &str = "| `ui.link_poll_interval` |";
/// The registry of `reliability.md`, which holds the row of `ui.link_poll_interval`.
const REGISTRY: &str = include_str!("../../../../../docs/architecture/reliability.md");

/// Return the instant `seconds` after the start of the clock. A negative value is before it.
pub(super) fn at(seconds: i64) -> Timestamp {
    let start = NOW_SECONDS.checked_add(seconds).unwrap();
    Timestamp::from(OffsetDateTime::from_unix_timestamp(start).unwrap())
}

/// Return the hash that the seeded approved version 2 of `R-100` has (`seed_recipe`).
fn approved_hash() -> Sha256 {
    Sha256::from([0_u8; 32])
}

/// Return another hash than the hash of the approved version.
fn other_hash() -> Sha256 {
    Sha256::from([1_u8; 32])
}

/// Apply one report for `M7` with the state and the loaded recipe.
async fn report(world: &World, state: MachineState, loaded: Option<(&str, u32, Sha256)>) {
    let entry = StatusEntry {
        machine: MachineCode::parse("M7").unwrap(),
        state,
        loaded: loaded.map(|(reference, version, hash)| LoadedRecipe {
            reference: ReferenceNumber::parse(reference).unwrap(),
            version,
            content_sha256: hash,
        }),
        claim: None,
    };
    let report = StatusReport {
        account: UserId::from(Uuid::from_u128(ADAPTER_NUMBER)),
        run_id: AdapterRunId::from(Uuid::from_u128(1)),
        seq: ReportSeq::parse(1).unwrap(),
        entries: vec![entry],
    };
    let outcomes = world
        .fixture
        .store
        .record(&report, &LinkPolicy::default())
        .await
        .unwrap();
    assert_eq!(outcomes.len(), 1);
}

/// Return a request of `M7` in the stored state `state` with the id number `number`.
pub(super) fn request(number: u128, state: LoadRequestState) -> LoadRequestRow {
    LoadRequestRow {
        id: LoadRequestId::from(Uuid::from_u128(number)),
        machine: MachineId::from(M7_ID),
        version: RecipeVersionId::from(APPROVED_ID),
        content_sha256: approved_hash(),
        requested_by: UserId::from(Uuid::from_u128(1)),
        requested_at: at(-500),
        claim_deadline: at(-440),
        state,
        claimed_by: None,
        claimed_at: None,
        result_deadline: None,
        ended_at: None,
        released_by: None,
        released_at: None,
        reported_at: None,
        received: None,
        outcome: None,
    }
}

/// Return a request that the adapter claimed and whose result deadline has passed.
pub(super) fn unknown_request() -> LoadRequestRow {
    LoadRequestRow {
        claimed_by: Some(UserId::from(Uuid::from_u128(ADAPTER_NUMBER))),
        claimed_at: Some(at(-400)),
        result_deadline: Some(at(-100)),
        ..request(5, LoadRequestState::Claimed)
    }
}

/// Return a request that succeeded 200 seconds ago.
fn succeeded_request() -> LoadRequestRow {
    LoadRequestRow {
        claimed_by: Some(UserId::from(Uuid::from_u128(ADAPTER_NUMBER))),
        claimed_at: Some(at(-400)),
        result_deadline: Some(at(-100)),
        reported_at: Some(at(-200)),
        ..request(6, LoadRequestState::Succeeded)
    }
}

/// Send `GET /machines/M7` as an Operator in `lang` and return the status part.
async fn panel_of_m7(world: &World, lang: Lang) -> String {
    let reply = world
        .get(&world.operator, "/machines/M7", &[cookie_of(lang)])
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_clean_html(&reply.body);
    panel_in(main_of(&reply.body)).to_owned()
}

/// Return the element `#machine-link-panel` of `main`, from its start tag to its `</div>`.
///
/// The status part holds no other `div`, so the first `</div>` ends it.
fn panel_in(main: &str) -> &str {
    let start = main.find("<div id=\"machine-link-panel\"");
    assert!(start.is_some(), "no status part: {main}");
    let rest = main.get(start.unwrap()..).unwrap();
    rest.split_inclusive("</div>").next().unwrap()
}

/// Assert that `panel` holds the badge of `word` with the icon `icon`, so a state never shows by
/// color alone (`design-system.md` 9).
fn assert_badge(panel: &str, icon: &str, word: &str) {
    let tail = format!("<span>{word}</span></span>");
    let end = panel.find(&tail);
    assert!(end.is_some(), "no badge with the word {word}: {panel}");
    let end = end.unwrap();
    let before = panel.get(..end).unwrap();
    let start = before.rfind("<span class=\"badge ").unwrap();
    let badge = panel.get(start..end).unwrap();
    assert!(
        badge.contains(&icon_tag(icon)),
        "badge {word} lacks the icon {icon}: {badge}"
    );
}

/// Return the start tag of the status part in `panel`.
fn status_tag(panel: &str) -> Tag {
    tags(panel).into_iter().next().unwrap()
}

// --- Spec "Link panel of the machine page": the states ------------------------------------------

#[tokio::test]
async fn machine_link_panel_without_a_report_shows_no_link_as_an_icon_and_a_word() {
    let world = world();
    for lang in [Lang::En, Lang::Pl] {
        let panel = panel_of_m7(&world, lang).await;
        assert_badge(&panel, "user-inactive", &text(lang, "link-state-no-link"));
        assert!(panel.contains(&text(lang, "link-field-state")), "{panel}");
        assert!(!panel.contains("<form"), "{panel}");
    }
}

#[tokio::test]
async fn machine_link_panel_shows_each_reported_state_with_its_icon_and_word() {
    let rows = [
        (
            MachineState::ReadyForChangeover,
            "alert-success",
            "ready-for-changeover",
        ),
        (MachineState::Running, "status-approved", "running"),
        (MachineState::Stopped, "diff-limit", "stopped"),
        (MachineState::Fault, "alert-error", "fault"),
    ];
    for (state, icon, key) in rows {
        let world = world();
        report(&world, state, None).await;
        for lang in [Lang::En, Lang::Pl] {
            let panel = panel_of_m7(&world, lang).await;
            assert_badge(&panel, icon, &text(lang, &format!("link-state-{key}")));
            assert!(
                !panel.contains(&text(lang, "link-state-no-link")),
                "{state}: {panel}"
            );
        }
    }
}

#[tokio::test]
async fn machine_link_panel_shows_the_loaded_version_that_equals_the_approved_version() {
    let world = world();
    report(
        &world,
        MachineState::Running,
        Some(("R-100", 2, approved_hash())),
    )
    .await;
    for lang in [Lang::En, Lang::Pl] {
        let panel = panel_of_m7(&world, lang).await;
        assert_badge(
            &panel,
            "status-approved",
            &text(lang, "link-loaded-approved"),
        );
        assert!(
            panel.contains("<span class=\"data\">R-100</span>"),
            "{panel}"
        );
        assert!(panel.contains("<span class=\"data\">2</span>"), "{panel}");
    }
}

#[tokio::test]
async fn machine_link_panel_shows_that_the_plc_holds_another_version_than_the_approved_one() {
    let world = world();
    report(
        &world,
        MachineState::Running,
        Some(("R-100", 1, other_hash())),
    )
    .await;
    for lang in [Lang::En, Lang::Pl] {
        let panel = panel_of_m7(&world, lang).await;
        assert_badge(&panel, "alert-warning", &text(lang, "link-loaded-other"));
        assert!(
            !panel.contains(&text(lang, "link-loaded-approved")),
            "{panel}"
        );
    }
}

#[tokio::test]
async fn machine_link_panel_shows_an_unknown_recipe_for_a_reference_that_the_machine_lacks() {
    let world = world();
    report(
        &world,
        MachineState::Running,
        Some(("R-999", 1, other_hash())),
    )
    .await;
    for lang in [Lang::En, Lang::Pl] {
        let panel = panel_of_m7(&world, lang).await;
        assert_badge(&panel, "alert-warning", &text(lang, "link-loaded-unknown"));
    }
}

#[tokio::test]
async fn machine_link_panel_shows_a_word_when_the_report_names_no_recipe() {
    let world = world();
    report(&world, MachineState::Running, None).await;
    let panel = panel_of_m7(&world, Lang::En).await;
    assert!(
        panel.contains(&text(Lang::En, "link-loaded-none")),
        "{panel}"
    );
}

#[tokio::test]
async fn machine_link_panel_shows_the_unknown_result_of_a_claimed_request_after_its_deadline() {
    let world = world();
    world.fixture.store.seed_load_request(&unknown_request());
    for lang in [Lang::En, Lang::Pl] {
        let panel = panel_of_m7(&world, lang).await;
        assert_badge(&panel, "alert-warning", &text(lang, "load-state-unknown"));
        assert!(!panel.contains("<form"), "{panel}");
    }
}

#[tokio::test]
async fn machine_link_panel_shows_the_last_finished_request_as_an_icon_and_a_word() {
    let world = world();
    world.fixture.store.seed_load_request(&succeeded_request());
    for lang in [Lang::En, Lang::Pl] {
        let panel = panel_of_m7(&world, lang).await;
        assert_badge(&panel, "alert-success", &text(lang, "load-state-succeeded"));
        assert!(
            panel.contains(&text(lang, "link-field-last-finished")),
            "{panel}"
        );
        assert!(panel.contains(&text(lang, "link-request-none")), "{panel}");
    }
}

/// Return the `dd` that follows the label `key` in `panel`, up to the next `dt` or the end.
fn item_of<'a>(panel: &'a str, lang: Lang, key: &str) -> &'a str {
    let label = format!("<dt>{}</dt>", text(lang, key));
    let start = panel.find(&label);
    assert!(start.is_some(), "no item {key}: {panel}");
    let rest = panel
        .get(start.unwrap().checked_add(label.len()).unwrap()..)
        .unwrap();
    rest.split("<dt>").next().unwrap()
}

#[tokio::test]
async fn machine_link_panel_shows_the_reference_number_and_the_version_number_of_each_request() {
    let world = world();
    world.fixture.store.seed_load_request(&succeeded_request());
    world.fixture.store.seed_load_request(&LoadRequestRow {
        claim_deadline: at(60),
        requested_at: at(-1),
        ..request(8, LoadRequestState::Pending)
    });
    for lang in [Lang::En, Lang::Pl] {
        let panel = panel_of_m7(&world, lang).await;
        for key in ["link-field-active", "link-field-last-finished"] {
            let item = item_of(&panel, lang, key);
            assert!(
                item.contains("<span class=\"data\">R-100</span>"),
                "{key}: {item}"
            );
            assert!(
                item.contains(&format!(
                    "<span>{}</span> <span class=\"data\">2</span>",
                    text(lang, "link-version-label")
                )),
                "{key}: {item}"
            );
        }
        assert_badge(&panel, "alert-info", &text(lang, "load-state-pending"));
        assert_badge(&panel, "alert-success", &text(lang, "load-state-succeeded"));
    }
}

#[tokio::test]
async fn machine_link_panel_shows_each_finished_request_state_with_its_icon_and_word() {
    let rows = [
        (LoadRequestState::Failed, "alert-error", "failed"),
        (LoadRequestState::Cancelled, "user-inactive", "cancelled"),
        (LoadRequestState::Expired, "user-inactive", "expired"),
        (LoadRequestState::Released, "user-inactive", "released"),
    ];
    for (state, icon, key) in rows {
        let world = world();
        let row = LoadRequestRow {
            ended_at: Some(at(-200)),
            released_at: Some(at(-200)),
            reported_at: Some(at(-200)),
            claimed_by: Some(UserId::from(Uuid::from_u128(ADAPTER_NUMBER))),
            claimed_at: Some(at(-400)),
            result_deadline: Some(at(-100)),
            ..request(7, state)
        };
        world.fixture.store.seed_load_request(&row);
        let panel = panel_of_m7(&world, Lang::En).await;
        assert_badge(&panel, icon, &text(Lang::En, &format!("load-state-{key}")));
    }
}

#[tokio::test]
async fn machine_link_panel_shows_a_pending_request_with_the_information_icon() {
    let world = world();
    let row = LoadRequestRow {
        claim_deadline: at(60),
        requested_at: at(-1),
        ..request(8, LoadRequestState::Pending)
    };
    world.fixture.store.seed_load_request(&row);
    let panel = panel_of_m7(&world, Lang::En).await;
    assert_badge(&panel, "alert-info", &text(Lang::En, "load-state-pending"));
}

#[tokio::test]
async fn machine_link_panel_shows_a_claimed_request_before_its_result_deadline_with_the_information_icon()
 {
    let world = world();
    let row = LoadRequestRow {
        result_deadline: Some(at(100)),
        ..unknown_request()
    };
    world.fixture.store.seed_load_request(&row);
    let panel = panel_of_m7(&world, Lang::En).await;
    assert_badge(&panel, "alert-info", &text(Lang::En, "load-state-claimed"));
    assert!(
        !panel.contains(&text(Lang::En, "load-state-unknown")),
        "{panel}"
    );
}

// --- Spec "Failure reason without free text" ------------------------------------------------------

/// Return a request of `M7` that failed 200 seconds ago.
///
/// The adapter sent `reason`, `written`, and `vendor_code`. The editor stored the same outcome.
fn failed_request(
    reason: LoadFailureReason,
    written: WrittenExtent,
    vendor_code: Option<u32>,
) -> LoadRequestRow {
    LoadRequestRow {
        received: Some(LoadResultBody::Failed {
            reason,
            written,
            vendor_code: vendor_code.map(|code| VendorCode::parse(i128::from(code)).unwrap()),
        }),
        outcome: Some(StoredOutcome::Failed { reason, written }),
        ..LoadRequestRow {
            claimed_by: Some(UserId::from(Uuid::from_u128(ADAPTER_NUMBER))),
            claimed_at: Some(at(-400)),
            result_deadline: Some(at(-100)),
            reported_at: Some(at(-200)),
            ..request(9, LoadRequestState::Failed)
        }
    }
}

/// Return the key of the word of a reason, for example `link-reason-interlock-refused`.
fn reason_key(reason: LoadFailureReason) -> String {
    format!("link-reason-{}", reason.as_str().replace('_', "-"))
}

/// Return the key of the word of a `written` value, for example `link-written-none`.
fn written_key(written: WrittenExtent) -> String {
    format!("link-written-{}", written.as_str())
}

/// Return the last finished item of the panel of `M7` after `row` is stored.
async fn last_finished_of(row: &LoadRequestRow, lang: Lang) -> String {
    let world = world();
    world.fixture.store.seed_load_request(row);
    let panel = panel_of_m7(&world, lang).await;
    item_of(&panel, lang, "link-field-last-finished").to_owned()
}

#[tokio::test]
async fn machine_link_panel_shows_the_reason_the_written_extent_and_the_vendor_code_of_a_failure() {
    let row = failed_request(
        LoadFailureReason::InterlockRefused,
        WrittenExtent::None,
        Some(1793),
    );
    for lang in [Lang::En, Lang::Pl] {
        let item = last_finished_of(&row, lang).await;
        assert!(
            item.contains(&text(lang, "link-reason-interlock-refused")),
            "{item}"
        );
        assert!(item.contains(&text(lang, "link-written-none")), "{item}");
        for label in [
            "link-failure-label-reason",
            "link-failure-label-written",
            "link-failure-label-vendor-code",
        ] {
            assert!(item.contains(&text(lang, label)), "{label}: {item}");
        }
        assert!(item.contains("<span class=\"data\">1793</span>"), "{item}");
    }
}

#[tokio::test]
async fn machine_link_panel_shows_the_word_unknown_for_an_unknown_extent_and_no_vendor_code() {
    let row = failed_request(
        LoadFailureReason::AdapterRestarted,
        WrittenExtent::Unknown,
        None,
    );
    for lang in [Lang::En, Lang::Pl] {
        let item = last_finished_of(&row, lang).await;
        assert!(
            item.contains(&text(lang, "link-reason-adapter-restarted")),
            "{item}"
        );
        assert!(item.contains(&text(lang, "link-written-unknown")), "{item}");
        assert!(
            !item.contains(&text(lang, "link-failure-label-vendor-code")),
            "{item}"
        );
        assert_eq!(item.matches("<span class=\"data\">").count(), 2, "{item}");
    }
}

#[tokio::test]
async fn machine_link_panel_shows_the_hash_mismatch_that_only_the_editor_sets() {
    let row = LoadRequestRow {
        received: Some(LoadResultBody::Succeeded {
            content_sha256: other_hash(),
        }),
        outcome: Some(StoredOutcome::Failed {
            reason: LoadFailureReason::HashMismatch,
            written: WrittenExtent::All,
        }),
        ..failed_request(LoadFailureReason::Other, WrittenExtent::All, None)
    };
    let item = last_finished_of(&row, Lang::En).await;
    assert!(
        item.contains(&text(Lang::En, "link-reason-hash-mismatch")),
        "{item}"
    );
    assert!(item.contains(&text(Lang::En, "link-written-all")), "{item}");
    assert!(
        !item.contains(&text(Lang::En, "link-failure-label-vendor-code")),
        "{item}"
    );
}

#[tokio::test]
async fn machine_link_panel_shows_a_word_of_the_bundle_for_each_reason_and_each_written_value() {
    let reasons = [
        "machine_not_ready",
        "interlock_refused",
        "plc_unreachable",
        "write_failed",
        "verify_failed",
        "document_changed",
        "adapter_restarted",
        "hash_mismatch",
        "other",
    ];
    let extents = ["none", "partial", "all", "unknown"];
    for (reason, written) in reasons.iter().zip(extents.iter().cycle()) {
        let reason = LoadFailureReason::from_stored(reason).unwrap();
        let written = WrittenExtent::parse(written).unwrap();
        let item = last_finished_of(&failed_request(reason, written, None), Lang::Pl).await;
        for key in [reason_key(reason), written_key(written)] {
            let word = text(Lang::Pl, &key);
            assert_ne!(word, key, "{key} is missing");
            assert!(item.contains(&word), "{key}: {item}");
        }
    }
}

#[tokio::test]
async fn machine_link_panel_shows_no_failure_line_for_a_request_that_did_not_fail() {
    for row in [succeeded_request(), request(7, LoadRequestState::Cancelled)] {
        let row = LoadRequestRow {
            ended_at: Some(at(-200)),
            ..row
        };
        let item = last_finished_of(&row, Lang::En).await;
        assert!(
            !item.contains(&text(Lang::En, "link-failure-label-reason")),
            "{item}"
        );
        assert!(
            !item.contains(&text(Lang::En, "link-failure-label-written")),
            "{item}"
        );
    }
}

// --- Spec "Refresh of the link panel": literal attributes and the hidden input ------------------

#[tokio::test]
async fn machine_link_panel_has_the_literal_poll_attributes_and_data_passive() {
    let world = world();
    let panel = panel_of_m7(&world, Lang::En).await;
    let tag = status_tag(&panel);
    assert_eq!(tag.name, "div");
    let expected = [
        ("id", Some("machine-link-panel")),
        ("hx-get", Some("")),
        ("hx-trigger", Some("every 5s")),
        ("hx-target", Some("this")),
        ("hx-swap", Some("outerHTML")),
        ("hx-include", Some("find input")),
        ("data-passive", None),
    ];
    let found: Vec<(&str, Option<&str>)> = tag
        .attributes
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_deref()))
        .collect();
    assert_eq!(found, expected, "{panel}");
    for tag in tags(&panel) {
        assert!(
            !tag.attributes
                .iter()
                .any(|(name, _value)| name == "role" || name == "aria-live"),
            "the status part has no role and no aria-live (design-system.md 10.15)"
        );
    }
}

#[tokio::test]
async fn machine_link_panel_poll_interval_equals_ui_link_poll_interval() {
    let row = REGISTRY
        .lines()
        .find(|line| line.starts_with(POLL_SECONDS_ROW))
        .unwrap();
    let value = row.split('|').nth(2).unwrap().trim();
    let mut words = value.split(' ');
    let seconds: u64 = words.next().unwrap().parse().unwrap();
    assert!(words.next().unwrap().starts_with('s'), "{row}");
    let world = world();
    let panel = panel_of_m7(&world, Lang::En).await;
    let trigger = status_tag(&panel)
        .attribute("hx-trigger")
        .unwrap()
        .to_owned();
    assert_eq!(trigger, format!("every {seconds}s"));
}

#[tokio::test]
async fn machine_link_panel_hx_attributes_hold_no_machine_code_and_no_identifier() {
    let world = world();
    let panel = panel_of_m7(&world, Lang::En).await;
    for tag in tags(&panel) {
        for (name, value) in &tag.attributes {
            if name.starts_with("hx-") {
                let value = value.as_deref().unwrap_or_default();
                assert!(!value.contains("M7"), "{name}={value}");
                assert!(!value.contains(&M7_ID.to_string()), "{name}={value}");
            }
        }
    }
}

#[tokio::test]
async fn machine_link_panel_holds_the_hidden_input_machine_id_with_the_identifier() {
    let world = world();
    let panel = panel_of_m7(&world, Lang::En).await;
    let inputs: Vec<Tag> = tags(&panel)
        .into_iter()
        .filter(|tag| tag.name == "input")
        .collect();
    assert_eq!(inputs.len(), 1, "{panel}");
    let input = inputs.first().unwrap();
    assert_eq!(input.attribute("type"), Some("hidden"));
    assert_eq!(input.attribute("name"), Some("machine_id"));
    assert_eq!(input.attribute("value"), Some(M7_ID.to_string().as_str()));
}

// --- Layout (design-system.md 10.15) ------------------------------------------------------------

#[tokio::test]
async fn machine_link_panel_stands_after_the_recipes_link_and_before_the_unit_heading() {
    let world = world();
    let reply = world.get_en(&world.operator, "/machines/M7").await;
    let main = main_of(&reply.body);
    let recipes = main.find("href=\"/recipes?machine=M7\"").unwrap();
    let heading = main
        .find(&format!(
            "<h2>{}</h2>",
            text(Lang::En, "link-panel-heading")
        ))
        .unwrap();
    let panel = main.find("<div id=\"machine-link-panel\"").unwrap();
    let units = main.find("<h2>Unit tree</h2>").unwrap();
    assert!(
        recipes < heading && heading < panel && panel < units,
        "{main}"
    );
}

#[tokio::test]
async fn machine_link_panel_shows_the_render_time_from_the_snapshot() {
    let world = world();
    let panel = panel_of_m7(&world, Lang::En).await;
    assert!(
        panel.contains(&text(Lang::En, "link-field-rendered")),
        "{panel}"
    );
    assert!(panel.contains("1970-01-12 13:46 UTC"), "{panel}");
}

// --- An archived machine has no panel -----------------------------------------------------------

#[tokio::test]
async fn machine_link_panel_is_absent_from_the_page_of_an_archived_machine() {
    let world = world();
    let reply = world
        .get_en(&world.engineer, &format!("/machines/by-id/{M12_ID}"))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    for needle in [
        "machine-link-panel",
        "machine_id",
        "data-passive",
        "every 5s",
    ] {
        assert!(!reply.body.contains(needle), "{needle}: {}", reply.body);
    }
    assert!(!reply.body.contains(&format!(
        "<h2>{}</h2>",
        text(Lang::En, "link-panel-heading")
    )));
}

// --- The words come from the bundles ------------------------------------------------------------

/// The keys that the status part uses. A missing key shows itself, so the test checks each one.
const PANEL_KEYS: [&str; 27] = [
    "link-panel-heading",
    "link-state-no-link",
    "link-state-ready-for-changeover",
    "link-state-running",
    "link-state-stopped",
    "link-state-fault",
    "load-state-pending",
    "load-state-claimed",
    "load-state-unknown",
    "load-state-succeeded",
    "load-state-failed",
    "load-state-cancelled",
    "load-state-expired",
    "load-state-released",
    "link-loaded-approved",
    "link-loaded-other",
    "link-loaded-unknown",
    "link-loaded-none",
    "link-field-state",
    "link-field-last-report",
    "link-field-loaded",
    "link-field-active",
    "link-field-last-finished",
    "link-field-rendered",
    "link-report-none",
    "link-request-none",
    "link-version-label",
];

#[test]
fn machine_link_panel_keys_exist_in_both_bundles_with_a_text_of_their_own() {
    for lang in [Lang::En, Lang::Pl] {
        for key in PANEL_KEYS {
            let word = text(lang, key);
            assert_ne!(word, key, "{key} is missing in {lang}");
            assert!(!word.is_empty(), "{key} in {lang}");
        }
    }
}
