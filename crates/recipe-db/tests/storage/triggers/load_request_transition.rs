//! Tests of section 4.16, `load_request_transition` (ADR-0227, migration 0020).
//!
//! The tests run as the table owner `recipe_migrator`. The trigger fires for every role.
//! A refused update leaves the row unchanged, and each negative test asserts that.

use sqlx::PgConnection;
use sqlx::postgres::PgQueryResult;
use uuid::Uuid;

use crate::support::fixtures::{self, TWIN_CAT};
use crate::support::{CHECK_VIOLATION, Role, TestDatabase, document_sql, migration_sql};

const MIGRATION: &str = "0020_machine_link.sql";
const IDENTITY: &str = "E-LNK-033";
const PAIR: &str = "E-LNK-030";
const FROZEN: &str = "E-LNK-037";
const CLAIM_SHAPE: &str = "E-LNK-034";
const RESULT_SHAPE: &str = "E-LNK-035";
const DEADLINE: &str = "E-LNK-036";
const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// The seven stored states of `load_request`.
const STATES: [&str; 7] = [
    "pending",
    "claimed",
    "succeeded",
    "failed",
    "cancelled",
    "expired",
    "released",
];

/// The updates of the legal transitions. `{user}` and `{other}` stand for the two accounts.
const CLAIM: &str = "state = 'claimed', claimed_by = '{user}', claimed_at = now(), \
                     result_deadline = now() + interval '120 seconds'";
const CLAIM_PAST: &str = "state = 'claimed', claimed_by = '{user}', \
                          claimed_at = now() - interval '300 seconds', \
                          result_deadline = now() - interval '180 seconds'";
const RELEASE: &str = "state = 'released', released_by = '{other}', released_at = now()";
const SUCCEED: &str = "state = 'succeeded', reported_at = now(), received_outcome = 'succeeded', \
                       received_sha256 = repeat('a', 64)";
const FAIL: &str = "state = 'failed', reported_at = now(), received_outcome = 'failed', \
                    received_reason = 'write_failed', received_written = 'partial', \
                    vendor_code = 7, reason = 'write_failed', written = 'partial'";
const MISMATCH: &str = "state = 'failed', reported_at = now(), received_outcome = 'succeeded', \
                        received_sha256 = repeat('b', 64), reason = 'hash_mismatch', written = 'all'";
const CANCEL: &str = "state = 'cancelled', ended_at = now()";
const EXPIRE: &str = "state = 'expired', ended_at = now()";

/// A stored request that the tests reach through legal transitions.
#[derive(Clone, Copy, Debug)]
enum Stored {
    Pending,
    Claimed,
    ClaimedPastDeadline,
    Released,
    Succeeded,
    SucceededAfterRelease,
    Failed,
    HashMismatch,
    Cancelled,
    Expired,
}

impl Stored {
    const ALL: [Self; 10] = [
        Self::Pending,
        Self::Claimed,
        Self::ClaimedPastDeadline,
        Self::Released,
        Self::Succeeded,
        Self::SucceededAfterRelease,
        Self::Failed,
        Self::HashMismatch,
        Self::Cancelled,
        Self::Expired,
    ];

    /// The updates that lead from a new `pending` request to this state.
    fn path(self) -> &'static [&'static str] {
        match self {
            Self::Pending => &[],
            Self::Claimed => &[CLAIM],
            Self::ClaimedPastDeadline => &[CLAIM_PAST],
            Self::Released => &[CLAIM, RELEASE],
            Self::Succeeded => &[CLAIM, SUCCEED],
            Self::SucceededAfterRelease => &[CLAIM, RELEASE, SUCCEED],
            Self::Failed => &[CLAIM, FAIL],
            Self::HashMismatch => &[CLAIM, MISMATCH],
            Self::Cancelled => &[CANCEL],
            Self::Expired => &[EXPIRE],
        }
    }

    /// The stored state name.
    fn state(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Claimed | Self::ClaimedPastDeadline => "claimed",
            Self::Released => "released",
            Self::Succeeded | Self::SucceededAfterRelease => "succeeded",
            Self::Failed | Self::HashMismatch => "failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
        }
    }
}

/// A migrated database, a session of the owner and one of the runtime role, and two accounts:
/// the claimant and the releaser.
struct World {
    conn: PgConnection,
    app: PgConnection,
    user: Uuid,
    other: Uuid,
}

async fn world() -> World {
    let database = TestDatabase::create().await;
    let mut conn = database.connect(Role::Migrator).await;
    let app = database.connect(Role::App).await;
    database.keep_until_thread_ends();
    let user = fixtures::user(&mut conn).await;
    let other = fixtures::user(&mut conn).await;
    World {
        conn,
        app,
        user,
        other,
    }
}

impl World {
    /// Replace `{user}` and `{other}` by the account ids.
    fn fill(&self, set: &str) -> String {
        set.replace("{user}", &self.user.to_string())
            .replace("{other}", &self.other.to_string())
    }

    /// Update the request with the `SET` list `set`.
    async fn update(&mut self, id: Uuid, set: &str) -> Result<PgQueryResult, sqlx::Error> {
        let statement = format!("UPDATE load_request SET {} WHERE id = $1", self.fill(set));
        sqlx::query(&statement)
            .bind(id)
            .execute(&mut self.conn)
            .await
    }

    /// Insert a request for a new machine and approved version, then walk to `stored`.
    async fn request(&mut self, stored: Stored) -> Uuid {
        let machine = fixtures::machine(&mut self.conn, TWIN_CAT).await;
        let recipe = fixtures::recipe(&mut self.conn, machine, TWIN_CAT, self.user).await;
        let version = fixtures::draft_version(&mut self.conn, recipe, TWIN_CAT, 1, self.user).await;
        fixtures::approve(&mut self.conn, version, self.user).await;
        let id = Uuid::new_v4();
        sqlx::query(&format!(
            "INSERT INTO load_request \
                 (id, machine_id, recipe_version_id, content_sha256, requested_by, requested_at, \
                  claim_deadline, state) \
             VALUES ($1, $2, $3, '{HASH}', $4, now(), now() + interval '60 seconds', 'pending')"
        ))
        .bind(id)
        .bind(machine)
        .bind(version)
        .bind(self.user)
        .execute(&mut self.conn)
        .await
        .unwrap();
        for set in stored.path() {
            self.update(id, set).await.unwrap();
        }
        id
    }

    /// The row as JSON, without a change of `updated_at` to hide.
    async fn snapshot(&mut self, id: Uuid) -> String {
        sqlx::query_scalar("SELECT to_jsonb(r)::text FROM load_request r WHERE id = $1")
            .bind(id)
            .fetch_one(&mut self.conn)
            .await
            .unwrap()
    }

    /// Walk to `stored`, apply `set`, and assert the refusal with `code` and an unchanged row.
    async fn assert_refused(&mut self, stored: Stored, set: &str, code: &str) {
        let id = self.request(stored).await;
        let before = self.snapshot(id).await;

        let result = self.update(id, set).await;

        assert_code(&format!("{stored:?}: {set}"), result, code);
        assert_eq!(
            self.snapshot(id).await,
            before,
            "{stored:?}: {set}: no change"
        );
    }

    /// Walk to `stored`, apply `set`, and assert the new state `to`.
    async fn assert_accepted(&mut self, stored: Stored, set: &str, to: &str) {
        let id = self.request(stored).await;

        let result = self.update(id, set).await;

        assert!(result.is_ok(), "{stored:?}: {set}: {result:?}");

        let state: String = sqlx::query_scalar("SELECT state FROM load_request WHERE id = $1")
            .bind(id)
            .fetch_one(&mut self.conn)
            .await
            .unwrap();
        assert_eq!(state, to, "{stored:?}: {set}");
    }
}

/// Assert SQLSTATE `23514` and a message that starts with `code`. `case` names the update.
fn assert_code(case: &str, result: Result<PgQueryResult, sqlx::Error>, code: &str) {
    let error = result.expect_err(&format!("{case}: the trigger refuses the update"));
    assert!(
        error.as_database_error().is_some(),
        "{case}: a database error, not {error}"
    );
    let database = error.as_database_error().unwrap();
    assert_eq!(
        database.code().as_deref(),
        Some(CHECK_VIOLATION),
        "{case}: {error}"
    );
    assert!(
        database.message().starts_with(code),
        "{case}: expected {code} at the start of {:?}",
        database.message()
    );
}

/// Whether the transition table of ADR-0227 permits the pair.
fn is_legal(from: &str, to: &str) -> bool {
    matches!(
        (from, to),
        ("pending", "claimed" | "cancelled" | "expired")
            | ("claimed", "claimed" | "succeeded" | "failed" | "released")
            | ("released", "succeeded" | "failed")
    )
}

#[test]
fn migration_0020_holds_the_sql_block_of_section_4_16() {
    let document = document_sql(&["4.16"], &[]);
    let file = migration_sql(MIGRATION);

    assert!(document.starts_with("CREATE FUNCTION load_request_transition()"));
    assert!(
        file.contains(&document),
        "0020_machine_link.sql lacks the SQL block of section 4.16"
    );
}

#[tokio::test]
async fn load_request_transition_accepts_each_legal_transition() {
    let mut world = world().await;
    let cases = [
        (Stored::Pending, CLAIM, "claimed"),
        (Stored::Pending, CANCEL, "cancelled"),
        (Stored::Pending, EXPIRE, "expired"),
        (Stored::Claimed, SUCCEED, "succeeded"),
        (Stored::Claimed, FAIL, "failed"),
        (Stored::Claimed, MISMATCH, "failed"),
        (Stored::Claimed, RELEASE, "released"),
        (Stored::Released, SUCCEED, "succeeded"),
        (Stored::Released, FAIL, "failed"),
        (Stored::Released, MISMATCH, "failed"),
    ];

    for (stored, set, to) in cases {
        world.assert_accepted(stored, set, to).await;
    }
}

#[tokio::test]
async fn load_request_transition_accepts_a_failure_without_a_vendor_code() {
    let mut world = world().await;

    world
        .assert_accepted(
            Stored::Claimed,
            "state = 'failed', reported_at = now(), received_outcome = 'failed', \
             received_reason = 'other', received_written = 'unknown', reason = 'other', \
             written = 'unknown'",
            "failed",
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_accepts_a_later_lease() {
    let mut world = world().await;

    world
        .assert_accepted(
            Stored::Claimed,
            "result_deadline = result_deadline + interval '60 seconds'",
            "claimed",
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_accepts_a_lease_that_keeps_the_deadline() {
    let mut world = world().await;

    world
        .assert_accepted(
            Stored::Claimed,
            "result_deadline = result_deadline",
            "claimed",
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_accepts_a_lease_after_the_old_deadline() {
    let mut world = world().await;

    world
        .assert_accepted(
            Stored::ClaimedPastDeadline,
            "result_deadline = now() + interval '120 seconds'",
            "claimed",
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_accepts_a_result_after_the_result_deadline() {
    let mut world = world().await;

    world
        .assert_accepted(Stored::ClaimedPastDeadline, SUCCEED, "succeeded")
        .await;
    world
        .assert_accepted(Stored::ClaimedPastDeadline, RELEASE, "released")
        .await;
}

#[tokio::test]
async fn load_request_transition_keeps_the_release_columns_of_a_late_result() {
    let mut world = world().await;
    let id = world.request(Stored::SucceededAfterRelease).await;

    let (by, has_time): (Option<Uuid>, bool) = sqlx::query_as(
        "SELECT released_by, released_at IS NOT NULL FROM load_request WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&mut world.conn)
    .await
    .unwrap();

    assert_eq!(by, Some(world.other));
    assert!(has_time);
}

#[tokio::test]
async fn load_request_transition_refuses_a_change_of_each_identity_column() {
    let mut world = world().await;
    let sets = [
        "id = gen_random_uuid()",
        "machine_id = gen_random_uuid()",
        "recipe_version_id = gen_random_uuid()",
        "content_sha256 = repeat('b', 64)",
        "requested_by = '{other}'",
        "requested_at = requested_at + interval '1 second'",
        "claim_deadline = claim_deadline + interval '1 second'",
    ];

    for set in sets {
        world.assert_refused(Stored::Pending, set, IDENTITY).await;
    }
}

#[tokio::test]
async fn load_request_transition_refuses_each_pair_outside_the_table() {
    let mut world = world().await;

    for stored in Stored::ALL {
        for to in STATES
            .into_iter()
            .filter(|to| !is_legal(stored.state(), to))
        {
            world
                .assert_refused(stored, &format!("state = '{to}'"), PAIR)
                .await;
        }
    }
}

#[tokio::test]
async fn load_request_transition_refuses_a_state_outside_the_seven_values() {
    let mut world = world().await;

    world
        .assert_refused(Stored::Pending, "state = 'unknown'", PAIR)
        .await;
}

#[tokio::test]
async fn load_request_transition_refuses_a_noop_update_of_a_final_row() {
    let mut world = world().await;

    for stored in [
        Stored::Succeeded,
        Stored::Failed,
        Stored::Cancelled,
        Stored::Expired,
    ] {
        world.assert_refused(stored, "reason = reason", PAIR).await;
    }
}

#[tokio::test]
async fn load_request_transition_refuses_a_change_of_a_set_claimant_or_release_column() {
    let mut world = world().await;
    let claimed = [
        "claimed_by = '{other}'",
        "claimed_by = NULL",
        "claimed_at = claimed_at + interval '1 second'",
        "claimed_at = NULL",
    ];
    let released = [
        "released_by = '{user}'",
        "released_by = NULL",
        "released_at = released_at + interval '1 second'",
        "released_at = NULL",
    ];

    for set in claimed {
        world.assert_refused(Stored::Claimed, set, FROZEN).await;
    }
    for set in released {
        let late = format!("{SUCCEED}, {set}");
        world.assert_refused(Stored::Released, &late, FROZEN).await;
    }
}

#[tokio::test]
async fn load_request_transition_refuses_a_late_result_that_changes_released_at() {
    let mut world = world().await;

    world
        .assert_refused(
            Stored::Released,
            &format!("{SUCCEED}, released_at = now() + interval '1 hour'"),
            FROZEN,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_refuses_a_claim_that_does_not_fit_its_state() {
    let mut world = world().await;
    let claims = [
        "state = 'claimed', claimed_at = now(), result_deadline = now()",
        "state = 'claimed', claimed_by = '{user}', result_deadline = now()",
        "state = 'claimed', claimed_by = '{user}', claimed_at = now()",
        "state = 'cancelled', ended_at = now(), claimed_by = '{user}'",
        "state = 'expired', ended_at = now(), result_deadline = now()",
    ];

    for set in claims {
        world
            .assert_refused(Stored::Pending, set, CLAIM_SHAPE)
            .await;
    }
    world
        .assert_refused(Stored::Claimed, "result_deadline = NULL", CLAIM_SHAPE)
        .await;
}

#[tokio::test]
async fn load_request_transition_refuses_a_release_that_does_not_fit_its_state() {
    let mut world = world().await;

    world
        .assert_refused(
            Stored::Claimed,
            "state = 'released', released_at = now()",
            CLAIM_SHAPE,
        )
        .await;
    world
        .assert_refused(
            Stored::Claimed,
            "state = 'released', released_by = '{other}'",
            CLAIM_SHAPE,
        )
        .await;
    world
        .assert_refused(Stored::Claimed, "state = 'released'", CLAIM_SHAPE)
        .await;
}

#[tokio::test]
async fn load_request_transition_refuses_released_at_on_a_claimed_row_that_keeps_its_state() {
    let mut world = world().await;

    world
        .assert_refused(Stored::Claimed, "released_at = now()", CLAIM_SHAPE)
        .await;
}

#[tokio::test]
async fn load_request_transition_refuses_a_release_column_outside_the_release() {
    let mut world = world().await;
    let sets = [
        format!("{SUCCEED}, released_by = '{{other}}', released_at = now()"),
        format!("{FAIL}, released_by = '{{other}}', released_at = now()"),
        "released_by = '{other}', released_at = now()".to_owned(),
    ];

    for set in sets {
        world
            .assert_refused(Stored::Claimed, &set, CLAIM_SHAPE)
            .await;
    }
    world
        .assert_refused(
            Stored::Pending,
            "state = 'cancelled', ended_at = now(), released_by = '{other}', released_at = now()",
            CLAIM_SHAPE,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_refuses_a_result_that_does_not_fit_the_state() {
    let mut world = world().await;
    let sets = [
        "state = 'succeeded'",
        "state = 'succeeded', received_outcome = 'succeeded', \
         received_sha256 = repeat('a', 64)",
        "state = 'succeeded', reported_at = now(), received_sha256 = repeat('a', 64)",
        "state = 'succeeded', reported_at = now(), received_outcome = 'succeeded'",
        "state = 'succeeded', reported_at = now(), received_outcome = 'succeeded', \
         received_sha256 = repeat('c', 64)",
        "state = 'succeeded', reported_at = now(), received_outcome = 'failed', \
         received_sha256 = repeat('a', 64)",
        "state = 'succeeded', reported_at = now(), received_outcome = 'succeeded', \
         received_sha256 = repeat('a', 64), reason = 'other'",
        "state = 'succeeded', reported_at = now(), received_outcome = 'succeeded', \
         received_sha256 = repeat('a', 64), ended_at = now()",
        "state = 'succeeded', reported_at = now(), received_outcome = 'succeeded', \
         received_sha256 = repeat('a', 64), vendor_code = 1",
    ];

    for set in sets {
        world
            .assert_refused(Stored::Claimed, set, RESULT_SHAPE)
            .await;
    }
}

#[tokio::test]
async fn load_request_transition_refuses_a_failure_that_does_not_fit_the_received_failure() {
    let mut world = world().await;
    let failed = "state = 'failed', reported_at = now(), received_outcome = 'failed', ";
    let sets = [
        "state = 'failed', received_outcome = 'failed', received_reason = 'other', \
         received_written = 'none', reason = 'other', written = 'none'"
            .to_owned(),
        format!("{failed}received_written = 'none', reason = 'other', written = 'none'"),
        format!("{failed}received_reason = 'other', reason = 'other', written = 'none'"),
        format!("{failed}received_reason = 'other', received_written = 'none', written = 'none'"),
        format!("{failed}received_reason = 'other', received_written = 'none', reason = 'other'"),
        format!(
            "{failed}received_reason = 'other', received_written = 'none', reason = 'write_failed', \
             written = 'none'"
        ),
        format!(
            "{failed}received_reason = 'other', received_written = 'none', reason = 'other', \
             written = 'all'"
        ),
        format!(
            "{failed}received_sha256 = repeat('a', 64), received_reason = 'other', \
             received_written = 'none', reason = 'other', written = 'none'"
        ),
    ];

    for set in sets {
        world
            .assert_refused(Stored::Claimed, &set, RESULT_SHAPE)
            .await;
    }
}

#[tokio::test]
async fn load_request_transition_refuses_a_hash_mismatch_that_does_not_fit_its_form() {
    let mut world = world().await;
    let mismatch = "state = 'failed', reported_at = now(), received_outcome = 'succeeded', ";
    let sets = [
        format!("{mismatch}reason = 'hash_mismatch', written = 'all'"),
        format!(
            "{mismatch}received_sha256 = repeat('a', 64), reason = 'hash_mismatch', written = 'all'"
        ),
        format!("{mismatch}received_sha256 = repeat('b', 64), reason = 'other', written = 'all'"),
        format!(
            "{mismatch}received_sha256 = repeat('b', 64), reason = 'hash_mismatch', written = 'none'"
        ),
        format!("{mismatch}received_sha256 = repeat('b', 64), reason = 'hash_mismatch'"),
        format!(
            "{mismatch}received_sha256 = repeat('b', 64), vendor_code = 1, \
             reason = 'hash_mismatch', written = 'all'"
        ),
        format!(
            "{mismatch}received_sha256 = repeat('b', 64), received_reason = 'other', \
             reason = 'hash_mismatch', written = 'all'"
        ),
    ];

    for set in sets {
        world
            .assert_refused(Stored::Claimed, &set, RESULT_SHAPE)
            .await;
    }
}

#[tokio::test]
async fn load_request_transition_refuses_an_end_time_or_a_result_outside_its_state() {
    let mut world = world().await;

    world
        .assert_refused(Stored::Pending, "state = 'cancelled'", RESULT_SHAPE)
        .await;
    world
        .assert_refused(Stored::Pending, "state = 'expired'", RESULT_SHAPE)
        .await;
    world
        .assert_refused(
            Stored::Pending,
            "state = 'cancelled', ended_at = now(), reported_at = now()",
            RESULT_SHAPE,
        )
        .await;
    world
        .assert_refused(Stored::Claimed, "ended_at = now()", RESULT_SHAPE)
        .await;
    world
        .assert_refused(Stored::Claimed, "reported_at = now()", RESULT_SHAPE)
        .await;
    world
        .assert_refused(
            Stored::Claimed,
            &format!("{RELEASE}, ended_at = now()"),
            RESULT_SHAPE,
        )
        .await;
    world
        .assert_refused(
            Stored::Pending,
            &format!("{CLAIM}, vendor_code = 1"),
            RESULT_SHAPE,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_refuses_a_deadline_change_outside_the_claim_and_the_lease() {
    let mut world = world().await;
    let later = "result_deadline = result_deadline + interval '1 second'";

    world
        .assert_refused(Stored::Claimed, &format!("{SUCCEED}, {later}"), DEADLINE)
        .await;
    world
        .assert_refused(Stored::Claimed, &format!("{FAIL}, {later}"), DEADLINE)
        .await;
    world
        .assert_refused(Stored::Claimed, &format!("{RELEASE}, {later}"), DEADLINE)
        .await;
    world
        .assert_refused(Stored::Released, &format!("{SUCCEED}, {later}"), DEADLINE)
        .await;
}

#[tokio::test]
async fn load_request_transition_refuses_an_earlier_result_deadline_in_a_lease() {
    let mut world = world().await;

    world
        .assert_refused(
            Stored::Claimed,
            "result_deadline = result_deadline - interval '1 second'",
            DEADLINE,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_gives_the_identity_code_before_the_pair_code() {
    let mut world = world().await;

    world
        .assert_refused(
            Stored::Succeeded,
            "requested_by = '{other}', state = 'pending'",
            IDENTITY,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_gives_the_pair_code_before_the_frozen_code() {
    let mut world = world().await;

    world
        .assert_refused(
            Stored::Claimed,
            "state = 'pending', claimed_by = '{other}'",
            PAIR,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_gives_the_frozen_code_before_the_claim_shape_code() {
    let mut world = world().await;

    world
        .assert_refused(
            Stored::Claimed,
            "claimed_by = '{other}', released_at = now()",
            FROZEN,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_gives_the_claim_shape_code_before_the_result_shape_code() {
    let mut world = world().await;

    world
        .assert_refused(
            Stored::Claimed,
            "released_at = now(), ended_at = now()",
            CLAIM_SHAPE,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_gives_the_result_shape_code_before_the_deadline_code() {
    let mut world = world().await;

    world
        .assert_refused(
            Stored::Claimed,
            "state = 'succeeded', result_deadline = result_deadline + interval '1 second'",
            RESULT_SHAPE,
        )
        .await;
}

#[tokio::test]
async fn load_request_transition_applies_to_the_runtime_role() {
    let mut world = world().await;
    let id = world.request(Stored::Claimed).await;

    let result = sqlx::query("UPDATE load_request SET state = 'pending' WHERE id = $1")
        .bind(id)
        .execute(&mut world.app)
        .await;

    assert_code("recipe_app", result, PAIR);
}
