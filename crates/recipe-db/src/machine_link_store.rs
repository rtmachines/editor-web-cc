//! `MachineLinkStore` on PostgreSQL: the status report of the adapter (tasks 5.1 and 5.2 of
//! `machine-link`, ADR-0227, design D5 and D7, `data-model.md` sections 3.19 and 6).
//!
//! The report runs in its own short transaction, like `LoginAttemptStore`. It writes no audit
//! entry. The steps run in this order, each in the order of the machine ids:
//!
//! 1. Resolve the codes and lock each live `machine` `FOR SHARE`.
//! 2. Upsert each row of `machine_link_state`. The run rule can refuse the write.
//! 3. Update each lease (task 5.3 adds the step).

use std::collections::HashMap;

use async_trait::async_trait;
use recipe_app::error::StorageError;
use recipe_app::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, MachineLinkStore, StatusEntry,
    StatusReport,
};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::{corrupt, map_error};

/// The table name of the defects.
const TABLE: &str = "machine_link_state";

/// Statement 1: the live machines of the report, locked `FOR SHARE` in the order of their ids.
///
/// The `ORDER BY` runs below the locking step, so two reports take the row locks in the same
/// order and cannot deadlock (ADR-0015, `data-model.md` section 6).
const LOCK_MACHINES: &str = "\
SELECT id, code FROM machine WHERE code = ANY($1) AND archived_at IS NULL ORDER BY id FOR SHARE";

/// Statement 2: the codes of the report that only an archived machine has.
const ARCHIVED_CODES: &str =
    "SELECT DISTINCT code FROM machine WHERE code = ANY($1) AND archived_at IS NOT NULL";

/// Statement 3: the upsert of one link state row, with the run rule of design D5.
///
/// `$9` is `stale_after` in seconds. The `WHERE` of `DO UPDATE` lets the write through in two
/// cases. The same run and account send a higher `seq`. Another run or account finds a stale
/// row, which means that `now()` is equal to or later than `received_at + stale_after`. A refused
/// write returns no row. The row of a refused write stays locked, so statement 4 reads it
/// unchanged. `received_at` never moves back, because a report that waited for a lock holds the
/// older `now()` of its transaction.
const UPSERT_LINK_STATE: &str = "\
INSERT INTO machine_link_state AS stored \
    (machine_id, state, run_id, seq, loaded_reference, loaded_version, loaded_sha256, \
     reported_by, received_at) \
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, now()) \
ON CONFLICT (machine_id) DO UPDATE SET \
    state = EXCLUDED.state, run_id = EXCLUDED.run_id, seq = EXCLUDED.seq, \
    loaded_reference = EXCLUDED.loaded_reference, loaded_version = EXCLUDED.loaded_version, \
    loaded_sha256 = EXCLUDED.loaded_sha256, reported_by = EXCLUDED.reported_by, \
    received_at = GREATEST(stored.received_at, EXCLUDED.received_at) \
WHERE CASE WHEN stored.run_id = EXCLUDED.run_id AND stored.reported_by = EXCLUDED.reported_by \
        THEN EXCLUDED.seq > stored.seq \
        ELSE EXCLUDED.received_at - stored.received_at >= make_interval(secs => $9) END \
RETURNING stored.machine_id";

/// Statement 4: tell whether the stored row belongs to the run and the account of the report.
///
/// The step runs only after a refused upsert. The refused upsert holds the row lock, so no other
/// report changes the row between the two statements.
const SAME_RUN: &str = "\
SELECT run_id = $2 AND reported_by = $3 FROM machine_link_state WHERE machine_id = $1";

/// The columns of statement 1.
#[derive(sqlx::FromRow)]
struct LiveMachine {
    id: Uuid,
    code: String,
}

/// The values that one upsert binds. The conversion runs before the transaction starts.
struct LinkValues<'a> {
    entry: &'a StatusEntry,
    code: String,
    version: Option<i32>,
}

impl<'a> LinkValues<'a> {
    fn new(entry: &'a StatusEntry) -> Result<Self, StorageError> {
        let version = entry
            .loaded
            .as_ref()
            .map(|loaded| i32::try_from(loaded.version))
            .transpose()
            .map_err(|error| corrupt(TABLE, error))?;
        Ok(Self {
            entry,
            code: entry.machine.to_string(),
            version,
        })
    }
}

/// The link store of `recipe-db`.
///
/// The type solves one problem: a status report writes no audit entry, so it cannot use
/// `UnitOfWork::commit`. It runs its steps in its own transaction and commits at the end.
pub(crate) struct PgMachineLinkStore {
    pool: PgPool,
}

impl PgMachineLinkStore {
    pub(crate) const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Step 1: lock the live machines of the report. The result is in the order of the machine ids.
async fn lock_machines(
    conn: &mut PgConnection,
    codes: &[String],
) -> Result<Vec<LiveMachine>, StorageError> {
    sqlx::query_as::<_, LiveMachine>(LOCK_MACHINES)
        .bind(codes)
        .fetch_all(conn)
        .await
        .map_err(map_error)
}

/// Read the codes of the report that have no live machine but an archived one.
async fn archived_codes(
    conn: &mut PgConnection,
    codes: &[String],
) -> Result<Vec<String>, StorageError> {
    sqlx::query_scalar(ARCHIVED_CODES)
        .bind(codes)
        .fetch_all(conn)
        .await
        .map_err(map_error)
}

/// Step 2: run the upsert of one entry. A refused write returns the reason.
///
/// The reason is `StaleSeq` for the stored run and account, otherwise `OtherRun` (ADR-0227 (cj)).
async fn upsert(
    conn: &mut PgConnection,
    machine: Uuid,
    report: &StatusReport,
    (values, policy): (&LinkValues<'_>, &LinkPolicy),
) -> Result<Option<EntryRefusal>, StorageError> {
    let entry = values.entry;
    let loaded = entry.loaded.as_ref();
    let written = sqlx::query(UPSERT_LINK_STATE)
        .bind(machine)
        .bind(entry.state.as_str())
        .bind(*report.run_id.as_uuid())
        .bind(report.seq.as_i64())
        .bind(loaded.map(|recipe| recipe.reference.as_str()))
        .bind(values.version)
        .bind(loaded.map(|recipe| recipe.content_sha256.to_string()))
        .bind(*report.account.as_uuid())
        .bind(policy.stale_after.as_secs_f64())
        .fetch_optional(&mut *conn)
        .await
        .map_err(map_error)?;
    if written.is_some() {
        return Ok(None);
    }
    let same: bool = sqlx::query_scalar(SAME_RUN)
        .bind(machine)
        .bind(*report.run_id.as_uuid())
        .bind(*report.account.as_uuid())
        .fetch_one(conn)
        .await
        .map_err(map_error)?;
    Ok(Some(if same {
        EntryRefusal::StaleSeq
    } else {
        EntryRefusal::OtherRun
    }))
}

/// Build the outcome of an applied entry.
///
/// Task 5.3 reads `pending` and `claimed` and decides `claim_lost`. Task 5.1 has no lease.
const fn applied() -> EntryResult {
    EntryResult::Applied {
        pending: None,
        claimed: None,
        claim_lost: None,
    }
}

/// Build the refusal of an entry without a live machine.
fn missing_machine(code: &str, archived: &[String]) -> EntryRefusal {
    if archived.iter().any(|stored| stored == code) {
        EntryRefusal::ArchivedMachine
    } else {
        EntryRefusal::UnknownMachine
    }
}

/// Build the outcome of a refused entry. Task 5.3 sets `claim_lost` for the run rule.
const fn refused(reason: EntryRefusal) -> EntryResult {
    EntryResult::Refused {
        reason,
        claim_lost: None,
    }
}

#[async_trait]
impl MachineLinkStore for PgMachineLinkStore {
    async fn record(
        &self,
        report: &StatusReport,
        policy: &LinkPolicy,
    ) -> Result<Vec<EntryOutcome>, StorageError> {
        let values = report
            .entries
            .iter()
            .map(LinkValues::new)
            .collect::<Result<Vec<_>, _>>()?;
        let codes: Vec<String> = values.iter().map(|value| value.code.clone()).collect();
        let by_code: HashMap<&str, &LinkValues<'_>> = values
            .iter()
            .map(|value| (value.code.as_str(), value))
            .collect();
        let mut tx = self
            .pool
            .begin_with("BEGIN ISOLATION LEVEL READ COMMITTED")
            .await
            .map_err(map_error)?;
        let live = lock_machines(&mut tx, &codes).await?;
        let archived = archived_codes(&mut tx, &codes).await?;
        let mut refusals: HashMap<&str, EntryRefusal> = HashMap::new();
        for machine in &live {
            if let Some(entry) = by_code.get(machine.code.as_str())
                && let Some(reason) = upsert(&mut tx, machine.id, report, (entry, policy)).await?
            {
                refusals.insert(entry.code.as_str(), reason);
            }
        }
        tx.commit().await.map_err(map_error)?;
        let live_codes: Vec<&str> = live.iter().map(|machine| machine.code.as_str()).collect();
        Ok(values
            .iter()
            .map(|value| EntryOutcome {
                machine: value.entry.machine,
                result: match refusals.get(value.code.as_str()) {
                    Some(reason) => refused(*reason),
                    None if live_codes.contains(&value.code.as_str()) => applied(),
                    None => refused(missing_machine(&value.code, &archived)),
                },
            })
            .collect())
    }
}
