//! Tests of the check `parameter_plc_symbol_format` of `parameter` (`data-model.md` section 3.12,
//! ADR-0231). The pattern holds the grammar of `PlcSymbol`: 1 to 255 printable ASCII characters,
//! with no space at either end. `NULL` means no symbol.
//!
//! The unique index `parameter_plc_symbol_ci_unique` (design D4) refuses two parameters of one
//! version with the same symbol when case does not count.
//!
//! The tests run as `recipe_migrator`, the owner of the tables.

use sqlx::PgConnection;
use uuid::Uuid;

use crate::support::fixtures::Draft;
use crate::support::{CHECK_VIOLATION, Role, TestDatabase, UNIQUE_VIOLATION, assert_constraint};

/// The constraints that the tests of this module violate.
pub const COVERED: &[&str] = &[
    "parameter_plc_symbol_format",
    "parameter_plc_symbol_ci_unique",
];

/// The longest symbol that the grammar permits.
const MAX_LENGTH: usize = 255;
/// A tag of the parameter. Each test inserts one parameter into a fresh database.
const TAG: &str = "P_SYMBOL";

/// Insert a parameter into a version with a tag and a symbol, or with no symbol for `None`.
async fn insert_tagged(
    conn: &mut PgConnection,
    draft: &Draft,
    version: Uuid,
    tag: &str,
    symbol: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO parameter \
             (recipe_version_id, plc_platform, unit_id, tag, name_en, description_en, \
              plc_type_id, plc_symbol, value) \
         VALUES ($1, 'TwinCat3', $2, $3, 'name', 'description', $4, $5, '0'::jsonb)",
    )
    .bind(version)
    .bind(draft.unit)
    .bind(tag)
    .bind(draft.dint)
    .bind(symbol)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Insert a parameter of the draft with a symbol, or with no symbol for `None`.
async fn insert_with_symbol(
    conn: &mut PgConnection,
    draft: &Draft,
    symbol: Option<&str>,
) -> Result<(), sqlx::Error> {
    insert_tagged(conn, draft, draft.version, TAG, symbol).await
}

/// Insert one parameter with the symbol and expect the check to refuse it.
async fn assert_refused(symbol: &str) {
    let mut conn = TestDatabase::create()
        .await
        .into_session(Role::Migrator)
        .await;
    let draft = Draft::create(&mut conn).await;

    let result = insert_with_symbol(&mut conn, &draft, Some(symbol)).await;

    assert_constraint(result, CHECK_VIOLATION, "parameter_plc_symbol_format");
}

/// Insert one parameter with the symbol and expect it to pass.
async fn assert_accepted(symbol: Option<&str>) {
    let mut conn = TestDatabase::create()
        .await
        .into_session(Role::Migrator)
        .await;
    let draft = Draft::create(&mut conn).await;

    insert_with_symbol(&mut conn, &draft, symbol).await.unwrap();

    let stored: Option<String> = sqlx::query_scalar("SELECT plc_symbol FROM parameter")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    assert_eq!(stored.as_deref(), symbol);
}

#[tokio::test]
async fn plc_symbol_format_rejects_an_empty_symbol() {
    assert_refused("").await;
}

#[tokio::test]
async fn plc_symbol_format_rejects_a_symbol_with_a_leading_space() {
    assert_refused(" MAIN.Speed").await;
}

#[tokio::test]
async fn plc_symbol_format_rejects_a_symbol_with_a_trailing_space() {
    assert_refused("MAIN.Speed ").await;
}

#[tokio::test]
async fn plc_symbol_format_rejects_a_symbol_of_only_a_space() {
    assert_refused(" ").await;
}

#[tokio::test]
async fn plc_symbol_format_rejects_a_symbol_of_256_characters() {
    assert_refused(&"A".repeat(MAX_LENGTH + 1)).await;
}

#[tokio::test]
async fn plc_symbol_format_rejects_a_non_ascii_character() {
    assert_refused("MAIN.Pr\u{0119}dko\u{015b}\u{0107}").await;
}

#[tokio::test]
async fn plc_symbol_format_rejects_a_control_character_and_a_line_feed() {
    assert_refused("MAIN.Speed\n").await;
    assert_refused("MAIN.\tSpeed").await;
}

#[tokio::test]
async fn plc_symbol_format_accepts_the_shortest_and_the_longest_symbol() {
    assert_accepted(Some("A")).await;
    assert_accepted(Some(&"A".repeat(MAX_LENGTH))).await;
}

#[tokio::test]
async fn plc_symbol_format_accepts_an_inner_space_and_the_symbols_of_the_design() {
    assert_accepted(Some("ns=4;s=MAIN.Recipe Speed")).await;
    assert_accepted(Some("MAIN.fbRecipe.nSpeed")).await;
    assert_accepted(Some("~!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}")).await;
}

#[tokio::test]
async fn plc_symbol_format_accepts_no_symbol() {
    assert_accepted(None).await;
}

/// The other tag of a second parameter in one version.
const OTHER_TAG: &str = "P_SYMBOL_2";

#[tokio::test]
async fn plc_symbol_unique_rejects_a_symbol_that_differs_only_in_case_in_one_version() {
    let mut conn = TestDatabase::create()
        .await
        .into_session(Role::Migrator)
        .await;
    let draft = Draft::create(&mut conn).await;
    insert_with_symbol(&mut conn, &draft, Some("MAIN.Speed"))
        .await
        .unwrap();

    let result = insert_tagged(
        &mut conn,
        &draft,
        draft.version,
        OTHER_TAG,
        Some("MAIN.SPEED"),
    )
    .await;

    assert_constraint(result, UNIQUE_VIOLATION, "parameter_plc_symbol_ci_unique");
}

#[tokio::test]
async fn plc_symbol_unique_accepts_the_same_symbol_in_two_versions() {
    let mut conn = TestDatabase::create()
        .await
        .into_session(Role::Migrator)
        .await;
    let draft = Draft::create(&mut conn).await;
    let other_version = draft.other_draft(&mut conn).await;
    insert_with_symbol(&mut conn, &draft, Some("MAIN.Speed"))
        .await
        .unwrap();

    insert_tagged(&mut conn, &draft, other_version, TAG, Some("MAIN.Speed"))
        .await
        .unwrap();
}

#[tokio::test]
async fn plc_symbol_unique_accepts_two_parameters_with_no_symbol_in_one_version() {
    let mut conn = TestDatabase::create()
        .await
        .into_session(Role::Migrator)
        .await;
    let draft = Draft::create(&mut conn).await;
    insert_with_symbol(&mut conn, &draft, None).await.unwrap();

    insert_tagged(&mut conn, &draft, draft.version, OTHER_TAG, None)
        .await
        .unwrap();
}
