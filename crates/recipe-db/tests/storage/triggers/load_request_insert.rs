//! Tests of section 4.15, `load_request_insert` (ADR-0227, migration 0020).
//!
//! The tests run as the table owner `recipe_migrator`. The trigger fires for every role.

use sqlx::PgConnection;
use sqlx::postgres::PgQueryResult;
use uuid::Uuid;

use crate::support::fixtures::{self, TWIN_CAT};
use crate::support::{Role, TestDatabase, assert_trigger, document_sql, migration_sql};

const NEW_REQUEST: &str = "E-LNK-031";
const FOREIGN_VERSION: &str = "E-LNK-032";
const MIGRATION: &str = "0020_machine_link.sql";
const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// A machine, an account, and an approved version of a recipe of that machine.
struct Parents {
    machine: Uuid,
    user: Uuid,
    version: Uuid,
}

async fn plant() -> (PgConnection, Parents) {
    let mut conn = TestDatabase::create()
        .await
        .into_session(Role::Migrator)
        .await;
    let machine = fixtures::machine(&mut conn, TWIN_CAT).await;
    let user = fixtures::user(&mut conn).await;
    let recipe = fixtures::recipe(&mut conn, machine, TWIN_CAT, user).await;
    let version = fixtures::draft_version(&mut conn, recipe, TWIN_CAT, 1, user).await;
    fixtures::approve(&mut conn, version, user).await;
    let parents = Parents {
        machine,
        user,
        version,
    };
    (conn, parents)
}

/// Insert a request. The test names the extra columns and values. `$4` is the account.
async fn insert_with(
    conn: &mut PgConnection,
    parents: &Parents,
    machine: Uuid,
    version: Uuid,
    columns: &'static str,
    values: &'static str,
) -> Result<PgQueryResult, sqlx::Error> {
    let statement = format!(
        "INSERT INTO load_request \
             (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state{columns}) \
         VALUES ($1, $2, $3, '{HASH}', $4, now(), now() + interval '60 seconds', 'pending'{values})"
    );
    sqlx::query(&statement)
        .bind(Uuid::new_v4())
        .bind(machine)
        .bind(version)
        .bind(parents.user)
        .execute(conn)
        .await
}

/// Insert a request for the machine and the version of `parents` with extra columns.
async fn insert(
    conn: &mut PgConnection,
    parents: &Parents,
    columns: &'static str,
    values: &'static str,
) -> Result<PgQueryResult, sqlx::Error> {
    insert_with(
        conn,
        parents,
        parents.machine,
        parents.version,
        columns,
        values,
    )
    .await
}

async fn count_requests(conn: &mut PgConnection) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM load_request")
        .fetch_one(conn)
        .await
        .unwrap()
}

/// Assert that `insert` with the extra column `column` and its `value` gives `E-LNK-031`.
async fn assert_new_request_refused(column: &'static str, value: &'static str) {
    let (mut conn, parents) = plant().await;

    let result = insert(&mut conn, &parents, column, value).await;

    assert_trigger(result, NEW_REQUEST);
    assert_eq!(count_requests(&mut conn).await, 0, "{column}: no row");
}

#[test]
fn migration_0020_holds_the_sql_block_of_section_4_15() {
    let document = document_sql(&["4.15"], &[]);
    let file = migration_sql(MIGRATION);

    assert!(document.starts_with("CREATE FUNCTION load_request_insert()"));
    assert!(
        file.contains(&document),
        "0020_machine_link.sql lacks the SQL block of section 4.15"
    );
}

#[tokio::test]
async fn load_request_insert_of_a_pending_request_is_accepted() {
    let (mut conn, parents) = plant().await;

    insert(&mut conn, &parents, "", "").await.unwrap();

    assert_eq!(count_requests(&mut conn).await, 1);
}

#[tokio::test]
async fn load_request_insert_in_the_state_succeeded_is_rejected() {
    let (mut conn, parents) = plant().await;

    let result = sqlx::query(&format!(
        "INSERT INTO load_request \
             (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state) \
         VALUES ($1, $2, $3, '{HASH}', $4, now(), now() + interval '60 seconds', 'succeeded')"
    ))
    .bind(Uuid::new_v4())
    .bind(parents.machine)
    .bind(parents.version)
    .bind(parents.user)
    .execute(&mut conn)
    .await;

    assert_trigger(result, NEW_REQUEST);
    assert_eq!(count_requests(&mut conn).await, 0);
}

#[tokio::test]
async fn load_request_insert_with_a_claimant_is_rejected() {
    assert_new_request_refused(", claimed_by", ", $4").await;
}

#[tokio::test]
async fn load_request_insert_with_a_claim_time_is_rejected() {
    assert_new_request_refused(", claimed_at", ", now()").await;
}

#[tokio::test]
async fn load_request_insert_with_a_result_deadline_is_rejected() {
    assert_new_request_refused(", result_deadline", ", now()").await;
}

#[tokio::test]
async fn load_request_insert_with_an_end_time_is_rejected() {
    assert_new_request_refused(", ended_at", ", now()").await;
}

#[tokio::test]
async fn load_request_insert_with_a_release_time_is_rejected() {
    assert_new_request_refused(", released_at", ", now()").await;
}

#[tokio::test]
async fn load_request_insert_with_a_releaser_is_rejected() {
    assert_new_request_refused(", released_by", ", $4").await;
}

#[tokio::test]
async fn load_request_insert_with_a_report_time_is_rejected() {
    assert_new_request_refused(", reported_at", ", now()").await;
}

#[tokio::test]
async fn load_request_insert_with_a_received_outcome_is_rejected() {
    assert_new_request_refused(", received_outcome", ", 'failed'").await;
}

#[tokio::test]
async fn load_request_insert_with_a_received_hash_is_rejected() {
    assert_new_request_refused(", received_sha256", ", repeat('b', 64)").await;
}

#[tokio::test]
async fn load_request_insert_with_a_received_reason_is_rejected() {
    assert_new_request_refused(", received_reason", ", 'other'").await;
}

#[tokio::test]
async fn load_request_insert_with_a_received_write_state_is_rejected() {
    assert_new_request_refused(", received_written", ", 'none'").await;
}

#[tokio::test]
async fn load_request_insert_with_a_vendor_code_is_rejected() {
    assert_new_request_refused(", vendor_code", ", 7").await;
}

#[tokio::test]
async fn load_request_insert_with_a_stored_reason_is_rejected() {
    assert_new_request_refused(", reason", ", 'hash_mismatch'").await;
}

#[tokio::test]
async fn load_request_insert_with_a_stored_write_state_is_rejected() {
    assert_new_request_refused(", written", ", 'all'").await;
}

#[tokio::test]
async fn load_request_insert_of_a_version_of_another_machine_is_rejected() {
    let (mut conn, parents) = plant().await;
    let other_machine = fixtures::machine(&mut conn, TWIN_CAT).await;

    let result = insert_with(&mut conn, &parents, other_machine, parents.version, "", "").await;

    assert_trigger(result, FOREIGN_VERSION);
    assert_eq!(count_requests(&mut conn).await, 0);
}

#[tokio::test]
async fn load_request_insert_of_a_missing_version_gives_the_trigger_code() {
    let (mut conn, parents) = plant().await;

    let result = insert_with(&mut conn, &parents, parents.machine, Uuid::new_v4(), "", "").await;

    assert_trigger(result, FOREIGN_VERSION);
}

#[tokio::test]
async fn load_request_insert_that_breaks_both_rules_gives_the_first_code() {
    let (mut conn, parents) = plant().await;
    let other_machine = fixtures::machine(&mut conn, TWIN_CAT).await;

    let result = insert_with(
        &mut conn,
        &parents,
        other_machine,
        parents.version,
        ", claimed_by",
        ", $4",
    )
    .await;

    assert_trigger(result, NEW_REQUEST);
    assert_eq!(count_requests(&mut conn).await, 0);
}

#[tokio::test]
async fn load_request_insert_on_conflict_do_nothing_still_checks_the_new_row() {
    let (mut conn, parents) = plant().await;
    let id = Uuid::new_v4();
    sqlx::query(&format!(
        "INSERT INTO load_request \
             (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state) \
         VALUES ($1, $2, $3, '{HASH}', $4, now(), now() + interval '60 seconds', 'pending')"
    ))
    .bind(id)
    .bind(parents.machine)
    .bind(parents.version)
    .bind(parents.user)
    .execute(&mut conn)
    .await
    .unwrap();

    let result = sqlx::query(&format!(
        "INSERT INTO load_request \
             (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
              claim_deadline, state, claimed_by) \
         VALUES ($1, $2, $3, '{HASH}', $4, now(), now() + interval '60 seconds', 'pending', $4) \
         ON CONFLICT (id) DO NOTHING"
    ))
    .bind(id)
    .bind(parents.machine)
    .bind(parents.version)
    .bind(parents.user)
    .execute(&mut conn)
    .await;

    assert_trigger(result, NEW_REQUEST);
    assert_eq!(count_requests(&mut conn).await, 1);
}
