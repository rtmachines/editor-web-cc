//! `MachineLinkStore` on PostgreSQL: the status report of the adapter (tasks 5.1 to 5.3 of
//! `machine-link`, ADR-0227, design D4 to D7, `data-model.md` sections 3.19, 3.20, and 6).
//!
//! The report runs in its own short transaction, like `LoginAttemptStore`. It writes no audit
//! entry. The steps run in this order, each in the order of the machine ids:
//!
//! 1. Resolve the codes and lock each live `machine` `FOR SHARE`.
//! 2. Upsert each row of `machine_link_state`. The run rule can refuse the write.
//! 3. Update each lease. An entry that the run rule refused only reads its `claim_lost`.
//! 4. Read `pending` and `claimed` of each applied entry.

use std::collections::HashMap;

use async_trait::async_trait;
use recipe_app::error::StorageError;
use recipe_app::ports::{
    EntryOutcome, EntryRefusal, EntryResult, LinkPolicy, MachineLinkStore, OpenRequest,
    StatusEntry, StatusReport,
};
use recipe_domain::export::Sha256;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::recipe::ReferenceNumber;
use recipe_domain::timestamp::Timestamp;
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::error::{corrupt, map_error};

/// The table name of the defects of a link state row.
const TABLE: &str = "machine_link_state";

/// The table name of the defects of a load request row.
const REQUEST_TABLE: &str = "load_request";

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

/// Statement 5: the lease of one claimed request (design D4, ADR-0227 (ag)).
///
/// `$4` is `result_timeout` in seconds. The `UPDATE` locks the row, and `GREATEST` keeps the later
/// deadline. A report that took its `now()` before a parallel lease and got the lock after it
/// therefore never moves the deadline back. A request that is not `claimed` by this account on
/// this machine gives no row, so the lock waits for a parallel release or result and then
/// re-reads the state. The lease also applies after the old `result_deadline`.
const LEASE_REQUEST: &str = "\
UPDATE load_request \
SET result_deadline = GREATEST(result_deadline, now() + make_interval(secs => $4)) \
WHERE id = $1 AND machine_id = $2 AND state = 'claimed' AND claimed_by = $3 \
RETURNING id";

/// Statement 6: tell whether a request is `claimed` by this account on this machine.
///
/// A refused entry reads the answer and writes nothing (ADR-0227 (u)).
const HOLDS_CLAIM: &str = "\
SELECT EXISTS (SELECT 1 FROM load_request \
               WHERE id = $1 AND machine_id = $2 AND state = 'claimed' AND claimed_by = $3)";

/// Statement 7: the open request of a machine for an answer (ADR-0227 (t)).
///
/// One statement reads both fields on one snapshot. The group holds the request in the effective
/// state `pending`, which is before its `claim_deadline`, and the request in the stored state
/// `claimed` by `$2`, which includes `unknown`. Both alternatives stay under the machine
/// predicate. The reference and the number come from the version of the request. The unique
/// index `load_request_machine_id_active_unique` allows one `pending` or `claimed` request per
/// machine, so the statement returns at most one row. A claim that commits during two separate
/// reads could show the request in both fields.
const OPEN_REQUEST: &str = "\
SELECT l.id, l.state, r.reference_number, v.number, l.content_sha256, l.result_deadline \
FROM load_request l \
JOIN recipe_version v ON v.id = l.recipe_version_id \
JOIN recipe r ON r.id = v.recipe_id \
WHERE l.machine_id = $1 \
  AND ((l.state = 'pending' AND now() < l.claim_deadline) \
       OR (l.state = 'claimed' AND l.claimed_by = $2))";

/// The columns of statement 1.
#[derive(sqlx::FromRow)]
struct LiveMachine {
    id: Uuid,
    code: String,
}

/// The values that one upsert binds. The conversion runs before the transaction starts.
///
/// The use case has already refused a loaded version above `i32::MAX` (`E-LNK-009`). A version
/// that still fails the conversion is a defect of the caller, so it maps to a row defect.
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

/// The columns of statement 7.
#[derive(sqlx::FromRow)]
struct OpenRecord {
    id: Uuid,
    state: String,
    reference_number: String,
    number: i32,
    content_sha256: String,
    result_deadline: Option<OffsetDateTime>,
}

impl OpenRecord {
    /// Build the request of the answer. The code of the machine comes from the entry.
    fn into_open(self, entry: &StatusEntry) -> Result<OpenRequest, StorageError> {
        Ok(OpenRequest {
            id: LoadRequestId::from(self.id),
            machine: entry.machine,
            reference: ReferenceNumber::parse(&self.reference_number)
                .map_err(|error| corrupt(REQUEST_TABLE, error))?,
            version: u32::try_from(self.number).map_err(|error| corrupt(REQUEST_TABLE, error))?,
            content_sha256: Sha256::parse(&self.content_sha256)
                .map_err(|error| corrupt(REQUEST_TABLE, error))?,
            result_deadline: self.result_deadline.map(Timestamp::from),
        })
    }
}

/// Step 3: run the lease of one entry that names a `claim`. Return `true` for `claim_lost`.
///
/// An applied entry runs the lease and lost the claim when no row changes. A refused entry
/// writes nothing and lost the claim when no such request exists.
async fn lease(
    conn: &mut PgConnection,
    (machine, account): (Uuid, UserId),
    (claim, refused, policy): (LoadRequestId, bool, &LinkPolicy),
) -> Result<bool, StorageError> {
    if refused {
        let held: bool = sqlx::query_scalar(HOLDS_CLAIM)
            .bind(*claim.as_uuid())
            .bind(machine)
            .bind(*account.as_uuid())
            .fetch_one(conn)
            .await
            .map_err(map_error)?;
        return Ok(!held);
    }
    let leased = sqlx::query(LEASE_REQUEST)
        .bind(*claim.as_uuid())
        .bind(machine)
        .bind(*account.as_uuid())
        .bind(policy.result_timeout.as_secs_f64())
        .fetch_optional(conn)
        .await
        .map_err(map_error)?;
    Ok(leased.is_none())
}

/// Step 4: read `pending` and `claimed` of one applied entry, after its lease.
///
/// The one row of statement 7 goes into the field that its stored state names.
async fn open_requests(
    conn: &mut PgConnection,
    (machine, account): (Uuid, UserId),
    entry: &StatusEntry,
) -> Result<(Option<OpenRequest>, Option<OpenRequest>), StorageError> {
    let record = sqlx::query_as::<_, OpenRecord>(OPEN_REQUEST)
        .bind(machine)
        .bind(*account.as_uuid())
        .fetch_optional(conn)
        .await
        .map_err(map_error)?;
    let Some(record) = record else {
        return Ok((None, None));
    };
    let is_pending = match record.state.as_str() {
        "pending" => true,
        "claimed" => false,
        other => return Err(corrupt(REQUEST_TABLE, format!("unexpected state {other}"))),
    };
    let open = record.into_open(entry)?;
    Ok(if is_pending {
        (Some(open), None)
    } else {
        (None, Some(open))
    })
}

/// Build the refusal of an entry without a live machine.
fn missing_machine(code: &str, archived: &[String]) -> EntryRefusal {
    if archived.iter().any(|stored| stored == code) {
        EntryRefusal::ArchivedMachine
    } else {
        EntryRefusal::UnknownMachine
    }
}

/// Build the result of one live entry: the refusal of step 2, or the open requests of step 4.
async fn entry_result(
    conn: &mut PgConnection,
    place: (Uuid, UserId),
    entry: &StatusEntry,
    (refusal, claim_lost): (Option<EntryRefusal>, Option<LoadRequestId>),
) -> Result<EntryResult, StorageError> {
    match refusal {
        Some(reason) => Ok(EntryResult::Refused { reason, claim_lost }),
        None => {
            let (pending, claimed) = open_requests(conn, place, entry).await?;
            Ok(EntryResult::Applied {
                pending,
                claimed,
                claim_lost,
            })
        }
    }
}

/// Run steps 2 to 4 for the live machines, each step in the order of the machine ids.
///
/// The result of each live entry is keyed by its code.
async fn run_steps<'v>(
    conn: &mut PgConnection,
    live: &[LiveMachine],
    by_code: &HashMap<&'v str, &'v LinkValues<'_>>,
    (report, policy): (&StatusReport, &LinkPolicy),
) -> Result<HashMap<&'v str, EntryResult>, StorageError> {
    let mut refusals: HashMap<&str, EntryRefusal> = HashMap::new();
    for machine in live {
        if let Some(values) = by_code.get(machine.code.as_str())
            && let Some(reason) = upsert(conn, machine.id, report, (values, policy)).await?
        {
            refusals.insert(values.code.as_str(), reason);
        }
    }
    let mut lost: HashMap<&str, LoadRequestId> = HashMap::new();
    for machine in live {
        if let Some(values) = by_code.get(machine.code.as_str())
            && let Some(claim) = values.entry.claim
        {
            let refused = refusals.contains_key(values.code.as_str());
            let place = (machine.id, report.account);
            if lease(conn, place, (claim, refused, policy)).await? {
                lost.insert(values.code.as_str(), claim);
            }
        }
    }
    let mut results = HashMap::new();
    for machine in live {
        let Some(values) = by_code.get(machine.code.as_str()) else {
            continue;
        };
        let code = values.code.as_str();
        let place = (machine.id, report.account);
        let result = entry_result(
            conn,
            place,
            values.entry,
            (refusals.get(code).copied(), lost.get(code).copied()),
        )
        .await?;
        results.insert(code, result);
    }
    Ok(results)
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
        let mut live_results = run_steps(&mut tx, &live, &by_code, (report, policy)).await?;
        tx.commit().await.map_err(map_error)?;
        Ok(values
            .iter()
            .map(|value| EntryOutcome {
                machine: value.entry.machine,
                result: live_results.remove(value.code.as_str()).unwrap_or_else(|| {
                    EntryResult::Refused {
                        reason: missing_machine(&value.code, &archived),
                        claim_lost: None,
                    }
                }),
            })
            .collect())
    }
}
