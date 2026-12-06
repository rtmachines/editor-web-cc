//! HTMX tests of each error code of `AddParameter` (task 11.1, design D16).
//!
//! Each answer goes into `#error-panel` and keeps the URL (`api.md` section 5.3). An error of a
//! field also swaps the form out of band with the line under its input (ADR-0041 (e)).

use axum::http::StatusCode;
use recipe_domain::plant::limits::MAX_DEPTH;

use super::test_kit::{ADD, INT_FIELDS, assert_panel_error, changed, post_htmx};
use crate::pages::recipes::test_world::recipe_world;
use crate::pages::test_helpers::summary_lines;
use crate::test_support::plant::World;

/// One error case: the changed fields, the status, the code, and the input of the line.
type Case = (
    Vec<(&'static str, Option<&'static str>)>,
    StatusCode,
    &'static str,
    Option<&'static str>,
);

/// Send the fields of `INT_FIELDS` with `changes` and assert the answer of `want`.
async fn assert_case(world: &World, path: &str, case: Case) {
    let (changes, status, code, input) = case;
    let before = world.fixture.snapshot();
    let pairs = changed(&INT_FIELDS, &changes);
    let reply = post_htmx(world, path, &pairs).await;
    assert_panel_error(&reply, status, code);
    if let Some(input) = input {
        let line = format!("<div class=\"field-error\" id=\"{input}-error\">");
        assert!(reply.body.contains(&line), "{code}: {}", reply.body);
        let link = format!("href=\"#{input}\"");
        assert!(reply.body.contains(&link), "{code}: {}", reply.body);
        assert!(
            reply.body.contains("<form id=\"parameter-new-form\""),
            "{code}"
        );
        assert!(reply.body.contains("hx-swap-oob=\"true\""), "{code}");
    }
    assert_grid_lines_only_under(&reply.body, code, input);
    assert_eq!(world.fixture.snapshot(), before, "{code}");
}

/// Assert that no input of the grid of a primitive except `input` has an error line or a link.
///
/// A fault of the value stands under the value input. A fault of a limit stands under the input of
/// its limit row (ADR-0039 (n), ADR-0041 (e)).
fn assert_grid_lines_only_under(body: &str, code: &str, input: Option<&str>) {
    for other in ["value-0", "limits-0-min", "limits-0-max"] {
        if input == Some(other) {
            continue;
        }
        let line = format!("id=\"{other}-error\"");
        assert!(!body.contains(&line), "{code} {other}: {body}");
        let link = format!("href=\"#{other}\"");
        assert!(!body.contains(&link), "{code} {other}: {body}");
    }
}

/// The cases of the fields of the definition.
fn definition_cases() -> Vec<Case> {
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    vec![
        (
            vec![("tag", Some("SPEED"))],
            StatusCode::CONFLICT,
            "E-RCP-014",
            Some("tag"),
        ),
        (
            vec![("tag", Some("bad tag"))],
            unprocessable,
            "E-WEB-008",
            Some("tag"),
        ),
        (
            vec![("unit_path", Some("U9"))],
            StatusCode::NOT_FOUND,
            "E-PLT-020",
            Some("unit_path"),
        ),
        (
            vec![("unit_path", Some("x"))],
            unprocessable,
            "E-PLT-017",
            Some("unit_path"),
        ),
        (
            vec![("type", Some("ARRAY[")), ("value_type", None)],
            unprocessable,
            "E-PLT-013",
            Some("type"),
        ),
    ]
}

/// The cases of the S7 address on the S7-300 of `M7`.
fn address_cases() -> Vec<Case> {
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    [
        ("", "E-RCP-003"),
        ("DB2.DBW0", "E-RCP-022"),
        ("DB9.DBW1", "E-RCP-023"),
        ("DB9.DBB0", "E-RCP-054"),
        ("DB16001.DBW0", "E-RCP-057"),
    ]
    .into_iter()
    .map(|(address, code)| {
        (
            vec![("s7_address", Some(address))],
            unprocessable,
            code,
            Some("s7_address"),
        )
    })
    .collect()
}

/// The cases of the value and of the limits. A fault of the value stands under the value input. A
/// fault of a limit stands under the first input of its limit row.
fn value_cases() -> Vec<Case> {
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    let limit = |min: &'static str, max: &'static str| {
        vec![
            ("limits[0].leaf_path", Some("")),
            ("limits[0].min", Some(min)),
            ("limits[0].max", Some(max)),
        ]
    };
    let path = vec![
        ("limits[0].leaf_path", Some(".x")),
        ("limits[0].max", Some("5")),
    ];
    vec![
        (
            vec![("value", Some("abc"))],
            unprocessable,
            "E-RCP-005",
            Some("value-0"),
        ),
        (
            limit("0", "10"),
            unprocessable,
            "E-RCP-004",
            Some("value-0"),
        ),
        (
            limit("", "99999"),
            unprocessable,
            "E-RCP-006",
            Some("limits-0-min"),
        ),
        (
            limit("10", "5"),
            unprocessable,
            "E-RCP-018",
            Some("limits-0-min"),
        ),
        (path, unprocessable, "E-RCP-017", None),
    ]
}

#[tokio::test]
async fn parameters_add_errors_of_the_definition_stand_under_their_input() {
    let world = recipe_world();
    for case in definition_cases() {
        assert_case(&world, ADD, case).await;
    }
}

#[tokio::test]
async fn parameters_add_errors_of_the_s7_address_stand_under_its_input() {
    let world = recipe_world();
    for case in address_cases() {
        assert_case(&world, ADD, case).await;
    }
}

#[tokio::test]
async fn parameters_add_errors_of_the_value_and_the_limits_stand_under_the_leaf() {
    let world = recipe_world();
    for case in value_cases() {
        assert_case(&world, ADD, case).await;
    }
}

#[tokio::test]
async fn parameters_add_a_limit_on_a_bool_leaf_gives_e_rcp_019() {
    let world = recipe_world();
    let changes = vec![
        ("type", Some("BOOL")),
        ("value_type", Some("BOOL")),
        ("value", Some("true")),
        ("s7_address", Some("DB9.DBX0.0")),
        ("limits[0].leaf_path", Some("")),
        ("limits[0].min", Some("0")),
    ];
    let case = (changes, StatusCode::UNPROCESSABLE_ENTITY, "E-RCP-019", None);
    assert_case(&world, ADD, case).await;
}

/// Assert that the error line `value-0-error` of `body` holds the code `code`.
pub(super) fn assert_value_line_holds(body: &str, code: &str) {
    let line = "<div class=\"field-error\" id=\"value-0-error\">";
    let (_before, rest) = body.split_once(line).unwrap();
    let text = rest.split("</div>").next().unwrap();
    assert!(text.contains(code), "{body}");
}

/// ADR-0137 (a), design D6: the form text `%00` of a `STRING(10)` value gives `E-RCP-005` under the
/// value input, and the draft holds no new parameter. The case compares the snapshot.
#[tokio::test]
async fn parameters_add_a_string_value_with_a_nul_gives_e_rcp_005_under_the_value() {
    let world = recipe_world();
    let before = world.fixture.snapshot();
    let changes = [
        ("type", Some("STRING(10)")),
        ("value_type", Some("STRING(10)")),
        ("s7_address", Some("DB9.DBB0")),
        ("value", Some("\0")),
    ];
    let pairs = changed(&INT_FIELDS, &changes);
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-RCP-005");
    assert_value_line_holds(&reply.body, "E-RCP-005");
    assert_eq!(world.fixture.snapshot(), before);
}

/// The fields of a new `REAL` parameter with the limit row `min` and `max` on the whole value.
fn real_limit_fields<'a>(min: Option<&'a str>, max: Option<&'a str>) -> Vec<(&'a str, &'a str)> {
    let changes = [
        ("type", Some("REAL")),
        ("value_type", Some("REAL")),
        ("s7_address", Some("DB9.DBD0")),
        ("value", Some("1")),
        ("limits[0].leaf_path", Some("")),
        ("limits[0].min", min),
        ("limits[0].max", max),
    ];
    changed(&INT_FIELDS, &changes)
}

/// Assert that the input `id` has one line of `E-RCP-055` and an invalid mark.
fn assert_precision_line(body: &str, id: &str) {
    let marker = "<span class=\"field-error-code\">E-RCP-055</span>";
    let start = format!("<div class=\"field-error\" id=\"{id}-error\">");
    let (_before, rest) = body.split_once(&start).unwrap_or(("", ""));
    let line = rest.split("</div>").next().unwrap_or_default();
    assert_eq!(line.matches(marker).count(), 1, "{id}: {body}");
    let link = format!("href=\"#{id}\"");
    assert!(body.contains(&link), "{id}: {body}");
}

#[tokio::test]
async fn parameters_add_a_real_row_with_8_digits_in_both_bounds_gives_a_line_under_each_bound() {
    let world = recipe_world();
    let before = world.fixture.snapshot();
    let pairs = real_limit_fields(Some("-100.00001"), Some("100.00001"));
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-RCP-055");
    assert!(reply.body.contains("Errors: 2."), "{}", reply.body);
    assert_precision_line(&reply.body, "limits-0-min");
    assert_precision_line(&reply.body, "limits-0-max");
    assert_eq!(world.fixture.snapshot(), before);
}

#[tokio::test]
async fn parameters_add_a_real_row_with_one_bad_bound_gives_one_line() {
    let world = recipe_world();
    let pairs = real_limit_fields(Some("-100.00001"), Some("100.0001"));
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-RCP-055");
    assert!(!reply.body.contains("Errors: 2."), "{}", reply.body);
    assert_precision_line(&reply.body, "limits-0-min");
    assert!(
        !reply.body.contains("id=\"limits-0-max-error\""),
        "{}",
        reply.body
    );
    let pairs = real_limit_fields(Some("-100.0001"), Some("100.00001"));
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_precision_line(&reply.body, "limits-0-max");
    assert!(
        !reply.body.contains("id=\"limits-0-min-error\""),
        "{}",
        reply.body
    );
}

#[tokio::test]
async fn parameters_add_a_type_above_the_depth_limit_gives_e_plt_018() {
    let world = recipe_world();
    let depth = usize::try_from(MAX_DEPTH.checked_add(1).unwrap()).unwrap();
    let text: &'static str = format!("{}INT", "ARRAY[1..2] OF ".repeat(depth)).leak();
    let changes = vec![("type", Some(text)), ("value_type", None)];
    let case = (
        changes,
        StatusCode::UNPROCESSABLE_ENTITY,
        "E-PLT-018",
        Some("type"),
    );
    assert_case(&world, ADD, case).await;
}

/// The form of a TwinCAT machine has no S7 address input, so the line stands in the summary only.
#[tokio::test]
async fn parameters_add_an_s7_address_on_twincat_gives_e_rcp_053() {
    let world = recipe_world();
    let changes = vec![("unit_path", Some("U1"))];
    let case = (changes, StatusCode::UNPROCESSABLE_ENTITY, "E-RCP-053", None);
    assert_case(&world, "/recipes/R-200/versions/1/parameters", case).await;
}

#[tokio::test]
async fn parameters_add_on_an_archived_unit_gives_e_plt_009() {
    let world = recipe_world();
    let archived = world
        .post(
            &world.engineer,
            "/machines/M7/units/U1.4.1/archive",
            "machine_id=73570001-0000-0000-0000-000000000007",
            false,
        )
        .await;
    assert_eq!(archived.status, StatusCode::SEE_OTHER, "{}", archived.body);
    let changes = vec![("unit_path", Some("U1.4.1"))];
    let case = (
        changes,
        StatusCode::CONFLICT,
        "E-PLT-009",
        Some("unit_path"),
    );
    assert_case(&world, ADD, case).await;
}

#[tokio::test]
async fn parameters_add_above_the_parameter_budget_gives_e_rcp_021() {
    let world = recipe_world();
    let large = world.fixture.seed_large_draft();
    let path = format!(
        "/recipes/{}/versions/{}/parameters",
        large.reference, large.number
    );
    let changes = vec![("s7_address", None)];
    let case = (changes, StatusCode::UNPROCESSABLE_ENTITY, "E-RCP-021", None);
    assert_case(&world, &path, case).await;
}

/// RR1-2, ADR-0041 (e): an error without an input still swaps the form out of band.
///
/// The form keeps the sent texts and has no error line and no `aria-invalid`, so no line of an
/// earlier answer stays under a valid input. The line stands only in the summary.
#[tokio::test]
async fn parameters_add_above_the_budget_swaps_the_form_without_a_stale_line() {
    let world = recipe_world();
    let large = world.fixture.seed_large_draft();
    let path = format!(
        "/recipes/{}/versions/{}/parameters",
        large.reference, large.number
    );
    let pairs = changed(&INT_FIELDS, &[("s7_address", None)]);
    let reply = post_htmx(&world, &path, &pairs).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-RCP-021");
    let (_panel, form) = reply
        .body
        .split_once("<form id=\"parameter-new-form\"")
        .unwrap();
    let first_tag = form.split('>').next().unwrap();
    assert!(first_tag.contains("hx-swap-oob=\"true\""), "{first_tag}");
    assert!(form.contains("value=\"NEW_P\""), "{form}");
    assert!(!form.contains("aria-invalid"), "{form}");
    assert!(!form.contains("class=\"field-error\""), "{form}");
    assert!(reply.body.contains("E-RCP-021"), "{}", reply.body);
}

#[tokio::test]
async fn parameters_add_errors_of_the_path_keep_the_url() {
    let world = recipe_world();
    let cases = [
        (
            "/recipes/R-100/versions/2/parameters",
            StatusCode::CONFLICT,
            "E-RCP-002",
        ),
        (
            "/recipes/R-999/versions/3/parameters",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
        (
            "/recipes/R-100/versions/x/parameters",
            StatusCode::NOT_FOUND,
            "E-WEB-005",
        ),
    ];
    for (path, status, code) in cases {
        let case = (Vec::new(), status, code, None);
        assert_case(&world, path, case).await;
    }
}

#[tokio::test]
async fn parameters_add_lists_two_bad_fields_at_once() {
    let world = recipe_world();
    let pairs = changed(
        &INT_FIELDS,
        &[("tag", Some("bad tag")), ("ordinal", Some("x"))],
    );
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    assert!(reply.body.contains("Errors: 2."), "{}", reply.body);
    for input in ["tag", "ordinal"] {
        let line = format!("id=\"{input}-error\"");
        assert!(reply.body.contains(&line), "{input}: {}", reply.body);
    }
}

/// Send the valid body with a bad `tag` and the pairs `extra`. Return the faults of the answer.
async fn one_line_faults(name: &str, extra: Vec<(&str, &str)>) -> Vec<String> {
    let world = recipe_world();
    let before = world.fixture.snapshot();
    let mut pairs = changed(&INT_FIELDS, &[("tag", Some("bad tag"))]);
    pairs.extend(extra);
    let reply = post_htmx(&world, ADD, &pairs).await;
    assert_panel_error(&reply, StatusCode::UNPROCESSABLE_ENTITY, "E-WEB-008");
    let mut faults = Vec::new();
    let lines = summary_lines(&reply.body);
    if lines != 1 {
        faults.push(format!("{name}: {lines} lines"));
    }
    if reply.body.contains("id=\"tag-error\"") || reply.body.contains("href=\"#tag\"") {
        faults.push(format!("{name}: a line under tag"));
    }
    if reply.body.contains("class=\"field-error\"") {
        faults.push(format!("{name}: a line under an input"));
    }
    if reply.body.contains("hx-swap-oob=\"true\"") {
        faults.push(format!("{name}: an out-of-band form"));
    }
    if world.fixture.snapshot() != before {
        faults.push(format!("{name}: the snapshot changed"));
    }
    faults
}

/// ADR-0138 (a), (b): a bad key of the form gives one line, also when `tag` is bad as well.
///
/// The reader stops at the bad key, so the bad `tag` gets no line and the form is not swapped. The
/// test lists the faults of all rows, so a failure shows every row that breaks the rule.
#[tokio::test]
async fn parameters_add_a_bad_key_with_a_bad_tag_gives_one_line_and_no_form() {
    let rows: [(&str, Vec<(&str, &str)>); 4] = [
        (
            "unknown and value path",
            vec![("bogus", "1"), ("value[*]", "2")],
        ),
        ("unknown only", vec![("bogus", "1")]),
        ("value path only", vec![("value[*]", "2")]),
        ("second ordinal", vec![("ordinal", "6")]),
    ];
    let mut faults = Vec::new();
    for (name, extra) in rows {
        faults.extend(one_line_faults(name, extra).await);
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
