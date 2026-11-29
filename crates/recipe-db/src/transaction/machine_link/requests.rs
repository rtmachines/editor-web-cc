//! The statements of the load request store (tasks 5.4 to 5.6, `data-model.md` sections 3.20 and 6, design D7).
//!
//! Each statement runs on the connection of the open transaction. A row image comes from
//! `to_jsonb` of the row, so it holds every column, as `data-model.md` section 10 says.

use std::time::Duration;

use recipe_app::error::StorageError;
use recipe_app::ports::{
    InsertedLoad, LinkStateRow, LoadRequestRow, LoadedRecipe, Locked, NewLoadRequest, RowImage,
};
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{AdapterRunId, LoadRequestId, MachineState, ReportSeq};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::{RecipeId, ReferenceNumber};
use recipe_domain::timestamp::Timestamp;
use serde_json::Value;
use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

use super::rows::{ImageRecord, RequestRecord, TABLE, columns};
use crate::error::{corrupt, map_error, missing_row};
use crate::interval::micros;

/// The table of the link state, for the errors of a corrupt row.
const LINK_TABLE: &str = "machine_link_state";

/// `now()` of the transaction.
const TRANSACTION_TIME: &str = "SELECT now()";

/// The link state of a machine without a lock (`RequestRecipeLoad` rule 5).
const LINK_STATE: &str = "\
SELECT machine_id, state, run_id, seq, loaded_reference, loaded_version, loaded_sha256, \
       reported_by, received_at \
FROM machine_link_state WHERE machine_id = $1";

/// `recipe FOR KEY SHARE`. The command changes no recipe row (ADR-0227).
const RECIPE_KEY_SHARE: &str = "SELECT machine_id FROM recipe WHERE id = $1 FOR KEY SHARE";

/// The request of a machine in the stored state `pending` or `claimed`, locked `FOR UPDATE`.
const LOCK_ACTIVE: &str = concat!(
    "SELECT ",
    columns!(),
    ", to_jsonb(r) AS image FROM load_request r \
     WHERE machine_id = $1 AND state IN ('pending', 'claimed') FOR UPDATE"
);

/// One request by id, locked `FOR UPDATE`, in any stored state.
const LOCK_REQUEST: &str = concat!(
    "SELECT ",
    columns!(),
    ", to_jsonb(r) AS image FROM load_request r WHERE id = $1 FOR UPDATE"
);

/// The request of a machine in the stored state `pending` or `claimed`, without a lock.
const ACTIVE: &str = concat!(
    "SELECT ",
    columns!(),
    " FROM load_request WHERE machine_id = $1 AND state IN ('pending', 'claimed')"
);

/// The insert of a new request. The time of the transaction gives `requested_at`, and
/// `claim_deadline` adds `claim_timeout` in whole microseconds. A known `id` inserts nothing.
const INSERT: &str = concat!(
    "INSERT INTO load_request (id, machine_id, recipe_version_id, content_sha256, requested_by, \
     requested_at, claim_deadline, state) \
     VALUES ($1, $2, $3, $4, $5, now(), now() + $6 * interval '1 microsecond', 'pending') \
     ON CONFLICT (id) DO NOTHING RETURNING ",
    columns!(),
    ", to_jsonb(load_request) AS image"
);

/// The move of a request to `expired`. The trigger `load_request_transition` checks the old state.
const EXPIRE: &str = "\
UPDATE load_request SET state = 'expired', ended_at = now() WHERE id = $1 \
RETURNING to_jsonb(load_request)";

/// The move of a request to `cancelled`. The trigger `load_request_transition` checks the old state.
const CANCEL: &str = "\
UPDATE load_request SET state = 'cancelled', ended_at = now() WHERE id = $1 \
RETURNING to_jsonb(load_request)";

/// The move of a request to `released`. The time of the transaction gives `released_at`.
const RELEASE: &str = "\
UPDATE load_request SET state = 'released', released_by = $2, released_at = now() WHERE id = $1 \
RETURNING to_jsonb(load_request)";

/// The move of a request to `claimed`. The time of the transaction gives `claimed_at`, and
/// `result_deadline` adds `result_timeout` in whole microseconds.
const CLAIM: &str = "\
UPDATE load_request \
SET state = 'claimed', claimed_by = $2, claimed_at = now(), \
    result_deadline = now() + $3 * interval '1 microsecond' \
WHERE id = $1 RETURNING to_jsonb(load_request)";

/// The machine of a request, without a lock. The identity columns never change (I26).
const REQUEST_MACHINE: &str = "SELECT machine_id FROM load_request WHERE id = $1";

/// A request by id, without a lock.
const BY_ID: &str = concat!("SELECT ", columns!(), " FROM load_request WHERE id = $1");

/// The columns of a link state row.
#[derive(sqlx::FromRow)]
pub(super) struct LinkRecord {
    pub(super) machine_id: Uuid,
    pub(super) state: String,
    pub(super) run_id: Uuid,
    pub(super) seq: i64,
    pub(super) loaded_reference: Option<String>,
    pub(super) loaded_version: Option<i32>,
    pub(super) loaded_sha256: Option<String>,
    pub(super) reported_by: Uuid,
    pub(super) received_at: OffsetDateTime,
}

/// Build the loaded recipe of the three `loaded_*` columns. The table checks that all are set or none.
fn loaded_recipe(record: &LinkRecord) -> Result<Option<LoadedRecipe>, StorageError> {
    let (Some(reference), Some(version), Some(hash)) = (
        record.loaded_reference.as_deref(),
        record.loaded_version,
        record.loaded_sha256.as_deref(),
    ) else {
        return Ok(None);
    };
    Ok(Some(LoadedRecipe {
        reference: ReferenceNumber::parse(reference).map_err(|error| corrupt(LINK_TABLE, error))?,
        version: u32::try_from(version).map_err(|error| corrupt(LINK_TABLE, error))?,
        content_sha256: recipe_domain::export::Sha256::parse(hash)
            .map_err(|error| corrupt(LINK_TABLE, error))?,
    }))
}

/// Build the row of the port from a link state record.
pub(super) fn link_row(record: LinkRecord) -> Result<LinkStateRow, StorageError> {
    Ok(LinkStateRow {
        machine: MachineId::from(record.machine_id),
        state: MachineState::parse(&record.state).map_err(|error| corrupt(LINK_TABLE, error))?,
        run_id: AdapterRunId::from(record.run_id),
        seq: ReportSeq::parse(i128::from(record.seq))
            .map_err(|error| corrupt(LINK_TABLE, error))?,
        loaded: loaded_recipe(&record)?,
        reported_by: UserId::from(record.reported_by),
        received_at: Timestamp::from(record.received_at),
    })
}

/// Return `now()` of the transaction.
pub(super) async fn transaction_time(
    connection: &mut PgConnection,
) -> Result<Timestamp, StorageError> {
    let now: OffsetDateTime = sqlx::query_scalar(TRANSACTION_TIME)
        .fetch_one(connection)
        .await
        .map_err(map_error)?;
    Ok(Timestamp::from(now))
}

/// Read the link state of a machine without a lock.
pub(super) async fn link_state(
    connection: &mut PgConnection,
    machine: MachineId,
) -> Result<Option<LinkStateRow>, StorageError> {
    sqlx::query_as::<_, LinkRecord>(LINK_STATE)
        .bind(*machine.as_uuid())
        .fetch_optional(connection)
        .await
        .map_err(map_error)?
        .map(link_row)
        .transpose()
}

/// Take `recipe FOR KEY SHARE` and tell whether the recipe exists.
pub(super) async fn lock_recipe_key_share(
    connection: &mut PgConnection,
    recipe: RecipeId,
) -> Result<bool, StorageError> {
    let found: Option<Uuid> = sqlx::query_scalar(RECIPE_KEY_SHARE)
        .bind(*recipe.as_uuid())
        .fetch_optional(connection)
        .await
        .map_err(map_error)?;
    Ok(found.is_some())
}

/// Build the locked request of a statement that returns the row and its image.
fn locked(record: Option<ImageRecord>) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
    record
        .map(|found| {
            Ok(Locked {
                state: found.record.into_row()?,
                before: RowImage::new(found.image),
            })
        })
        .transpose()
}

/// Take `load_request FOR UPDATE` for the active request of a machine.
pub(super) async fn lock_active(
    connection: &mut PgConnection,
    machine: MachineId,
) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
    let record = sqlx::query_as::<_, ImageRecord>(LOCK_ACTIVE)
        .bind(*machine.as_uuid())
        .fetch_optional(connection)
        .await
        .map_err(map_error)?;
    locked(record)
}

/// Take `load_request FOR UPDATE` for one request in any stored state.
pub(super) async fn lock_one(
    connection: &mut PgConnection,
    id: LoadRequestId,
) -> Result<Option<Locked<LoadRequestRow>>, StorageError> {
    let record = sqlx::query_as::<_, ImageRecord>(LOCK_REQUEST)
        .bind(*id.as_uuid())
        .fetch_optional(connection)
        .await
        .map_err(map_error)?;
    locked(record)
}

/// Read the active request of a machine without a lock.
pub(super) async fn active(
    connection: &mut PgConnection,
    machine: MachineId,
) -> Result<Option<LoadRequestRow>, StorageError> {
    sqlx::query_as::<_, RequestRecord>(ACTIVE)
        .bind(*machine.as_uuid())
        .fetch_optional(connection)
        .await
        .map_err(map_error)?
        .map(RequestRecord::into_row)
        .transpose()
}

/// Read a request by id without a lock.
pub(super) async fn by_id(
    connection: &mut PgConnection,
    id: LoadRequestId,
) -> Result<Option<LoadRequestRow>, StorageError> {
    sqlx::query_as::<_, RequestRecord>(BY_ID)
        .bind(*id.as_uuid())
        .fetch_optional(connection)
        .await
        .map_err(map_error)?
        .map(RequestRecord::into_row)
        .transpose()
}

/// Insert a request with `ON CONFLICT (id) DO NOTHING`.
///
/// A known id inserts nothing, and the next statement reads the stored row. The next statement
/// sees a row that a parallel transaction committed while this insert waited for it.
pub(super) async fn insert(
    connection: &mut PgConnection,
    new: &NewLoadRequest,
) -> Result<InsertedLoad, StorageError> {
    let claim_timeout = micros(TABLE, new.claim_timeout)?;
    let inserted = sqlx::query_as::<_, ImageRecord>(INSERT)
        .bind(*new.id.as_uuid())
        .bind(*new.machine.as_uuid())
        .bind(*new.version.as_uuid())
        .bind(new.content_sha256.to_string())
        .bind(*new.requested_by.as_uuid())
        .bind(claim_timeout)
        .fetch_optional(&mut *connection)
        .await
        .map_err(map_error)?;
    if let Some(found) = inserted {
        return Ok(InsertedLoad::Inserted {
            row: found.record.into_row()?,
            after: RowImage::new(found.image),
        });
    }
    by_id(connection, new.id)
        .await?
        .map(InsertedLoad::Existing)
        .ok_or_else(|| missing_row(TABLE))
}

/// Move a request to `expired` and set `ended_at`.
pub(super) async fn expire(
    connection: &mut PgConnection,
    id: LoadRequestId,
) -> Result<RowImage, StorageError> {
    image_of(sqlx::query_scalar(EXPIRE).bind(*id.as_uuid()), connection).await
}

/// Move a request to `cancelled` and set `ended_at`.
pub(super) async fn cancel(
    connection: &mut PgConnection,
    id: LoadRequestId,
) -> Result<RowImage, StorageError> {
    image_of(sqlx::query_scalar(CANCEL).bind(*id.as_uuid()), connection).await
}

/// Move a request to `claimed` by `by` and set `claimed_at` and `result_deadline`.
pub(super) async fn claim(
    connection: &mut PgConnection,
    id: LoadRequestId,
    by: UserId,
    result_timeout: Duration,
) -> Result<RowImage, StorageError> {
    let timeout = micros(TABLE, result_timeout)?;
    let statement = sqlx::query_scalar(CLAIM)
        .bind(*id.as_uuid())
        .bind(*by.as_uuid())
        .bind(timeout);
    image_of(statement, connection).await
}

/// Read `machine_id` of a request without a lock.
pub(super) async fn request_machine(
    connection: &mut PgConnection,
    id: LoadRequestId,
) -> Result<Option<MachineId>, StorageError> {
    let machine: Option<Uuid> = sqlx::query_scalar(REQUEST_MACHINE)
        .bind(*id.as_uuid())
        .fetch_optional(connection)
        .await
        .map_err(map_error)?;
    Ok(machine.map(MachineId::from))
}

/// Move a request to `released` and set `released_by` and `released_at`.
pub(super) async fn release(
    connection: &mut PgConnection,
    id: LoadRequestId,
    by: UserId,
) -> Result<RowImage, StorageError> {
    let statement = sqlx::query_scalar(RELEASE)
        .bind(*id.as_uuid())
        .bind(*by.as_uuid());
    image_of(statement, connection).await
}

/// Run an `UPDATE ... RETURNING to_jsonb(...)` and return the image after the change.
async fn image_of(
    statement: sqlx::query::QueryScalar<'_, sqlx::Postgres, Value, sqlx::postgres::PgArguments>,
    connection: &mut PgConnection,
) -> Result<RowImage, StorageError> {
    let image = statement
        .fetch_optional(connection)
        .await
        .map_err(map_error)?;
    image.map(RowImage::new).ok_or_else(|| missing_row(TABLE))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A statement that selects the request columns names each of them once.
    #[test]
    fn the_statements_name_every_column_of_a_request() {
        for column in [
            "recipe_version_id",
            "received_sha256",
            "vendor_code",
            "written",
        ] {
            assert!(BY_ID.contains(column), "{column}");
            assert!(LOCK_ACTIVE.contains(column), "{column}");
            assert!(LOCK_REQUEST.contains(column), "{column}");
            assert!(ACTIVE.contains(column), "{column}");
            assert!(INSERT.contains(column), "{column}");
        }
    }

    /// The claim timeout binds as whole microseconds, so the result is exact.
    #[test]
    fn the_claim_timeout_binds_as_microseconds() {
        assert_eq!(micros(TABLE, Duration::from_secs(60)).unwrap(), 60_000_000);
    }
}
