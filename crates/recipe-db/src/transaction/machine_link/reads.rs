//! The read of `GetMachineLink` (task 5.9, `data-model.md` sections 3.19, 3.20, and 6, design D6).
//!
//! One statement reads the link state, the active request, the last finished request, and the
//! approved hash of the loaded recipe. A statement sees one snapshot at `READ COMMITTED`, so the
//! four parts agree. The finish times use `now()` of the transaction, as the effective states do.

use recipe_app::error::StorageError;
use recipe_app::ports::{LinkStateRow, LinkedRequest, LoadedLookup, MachineLinkView};
use recipe_domain::export::Sha256;
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::ReferenceNumber;
use recipe_domain::timestamp::Timestamp;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row as _};
use time::OffsetDateTime;
use uuid::Uuid;

use super::requests::{LinkRecord, link_row};
use super::rows::{RequestRecord, prefixed_columns};
use crate::error::{corrupt, map_error};

/// The finish time of a request in a stored final state (`domain-model.md` section 2.5).
///
/// It uses stored columns only, so the index `load_request_machine_id_finished_at_idx` holds it
/// (`data-model.md` section 3.20). The text must equal the index expression, or the planner cannot
/// use the index. It is `NULL` for the stored states `pending` and `claimed`.
macro_rules! stored_finished_at {
    () => {
        "CASE r.state \
             WHEN 'succeeded' THEN r.reported_at \
             WHEN 'failed' THEN r.reported_at \
             WHEN 'cancelled' THEN r.ended_at \
             WHEN 'expired' THEN r.ended_at \
             WHEN 'released' THEN r.released_at \
         END"
    };
}

/// The read. `$1` is the machine.
///
/// - `l` is the link state, and `a` is the request in the stored state `pending` or `claimed`.
/// - `f` is the last finished request. The order is the latest finish time, then the later
///   `requested_at`, then the higher `id`. A `pending` request past its deadline counts as finished.
///   Two candidates give `f`, so the read never scans the history of the machine. The first is the
///   latest request in a stored final state, from the partial index
///   `load_request_machine_id_finished_at_idx`. The second is the `pending` request past its
///   deadline. It is the only `pending` request of the machine, because the partial unique index
///   allows one request in the stored state `pending` or `claimed`.
/// - `av` and `ar` are the version and the recipe of `a`. `fv` and `fr` are those of `f`. They give
///   the reference number and the version number of each request, so the read stays one statement.
/// - `k` is the recipe of the machine with the reference that the link reports as loaded, with the
///   stored hash of its approved version. A recipe in the table is known, also when it is archived.
const MACHINE_LINK: &str = concat!(
    "SELECT now() AS read_at, \
     l.machine_id AS l_machine_id, l.state AS l_state, l.run_id AS l_run_id, l.seq AS l_seq, \
     l.loaded_reference AS l_loaded_reference, l.loaded_version AS l_loaded_version, \
     l.loaded_sha256 AS l_loaded_sha256, l.reported_by AS l_reported_by, \
     l.received_at AS l_received_at, ",
    prefixed_columns!("a", "a_"),
    ", ",
    prefixed_columns!("f", "f_"),
    ", ar.reference_number AS a_reference_number, av.number AS a_version_number, \
     fr.reference_number AS f_reference_number, fv.number AS f_version_number, \
     k.recipe_id AS k_recipe_id, k.approved_sha256 AS k_approved_sha256 \
     FROM (SELECT 1) AS one \
     LEFT JOIN machine_link_state l ON l.machine_id = $1 \
     LEFT JOIN load_request a ON a.machine_id = $1 AND a.state IN ('pending', 'claimed') \
     LEFT JOIN recipe_version av ON av.id = a.recipe_version_id \
     LEFT JOIN recipe ar ON ar.id = av.recipe_id \
     LEFT JOIN LATERAL ( \
         SELECT c.* FROM ( \
             ( SELECT r.*, ",
    stored_finished_at!(),
    " AS finished_at FROM load_request r \
               WHERE r.machine_id = $1 \
                 AND r.state IN ('succeeded', 'failed', 'cancelled', 'expired', 'released') \
                 AND ",
    stored_finished_at!(),
    " IS NOT NULL \
               ORDER BY ",
    stored_finished_at!(),
    " DESC, r.requested_at DESC, r.id DESC LIMIT 1 ) \
             UNION ALL \
             ( SELECT r.*, r.claim_deadline AS finished_at FROM load_request r \
               WHERE r.machine_id = $1 AND r.state = 'pending' AND now() >= r.claim_deadline ) \
         ) c \
         ORDER BY c.finished_at DESC, c.requested_at DESC, c.id DESC LIMIT 1 \
     ) f ON TRUE \
     LEFT JOIN recipe_version fv ON fv.id = f.recipe_version_id \
     LEFT JOIN recipe fr ON fr.id = fv.recipe_id \
     LEFT JOIN LATERAL ( \
         SELECT rc.id AS recipe_id, ( \
             SELECT v.content_sha256 FROM recipe_version v \
             WHERE v.recipe_id = rc.id AND v.status = 'approved' AND v.deleted_at IS NULL \
         ) AS approved_sha256 \
         FROM recipe rc \
         WHERE rc.machine_id = $1 AND rc.reference_number = l.loaded_reference \
     ) k ON TRUE"
);

/// The request in the stored state `pending` or `claimed` of one machine, with the reference number
/// and the version number of its version. `$1` is the machine.
///
/// The partial unique index `load_request_machine_id_active_unique` finds the row, so the
/// statement reads no other request of the machine.
const ACTIVE_REQUEST: &str = concat!(
    "SELECT ",
    prefixed_columns!("a", "a_"),
    ", ar.reference_number AS a_reference_number, av.number AS a_version_number \
     FROM load_request a \
     JOIN recipe_version av ON av.id = a.recipe_version_id \
     JOIN recipe ar ON ar.id = av.recipe_id \
     WHERE a.machine_id = $1 AND a.state IN ('pending', 'claimed')"
);

/// Build the link state of the columns that the statement named with the prefix `l_`.
fn link_state(row: &PgRow) -> Result<Option<LinkStateRow>, StorageError> {
    let Some(machine_id) = row
        .try_get::<Option<Uuid>, _>("l_machine_id")
        .map_err(map_error)?
    else {
        return Ok(None);
    };
    let record = LinkRecord {
        machine_id,
        state: row.try_get("l_state").map_err(map_error)?,
        run_id: row.try_get("l_run_id").map_err(map_error)?,
        seq: row.try_get("l_seq").map_err(map_error)?,
        loaded_reference: row.try_get("l_loaded_reference").map_err(map_error)?,
        loaded_version: row.try_get("l_loaded_version").map_err(map_error)?,
        loaded_sha256: row.try_get("l_loaded_sha256").map_err(map_error)?,
        reported_by: row.try_get("l_reported_by").map_err(map_error)?,
        received_at: row.try_get("l_received_at").map_err(map_error)?,
    };
    link_row(record).map(Some)
}

/// Build the request of the columns that the statement named with `prefix`, with the reference
/// number and the version number of its version.
///
/// The foreign keys make both values present when the request is. A missing value is a corrupt row.
fn request(row: &PgRow, prefix: &str) -> Result<Option<LinkedRequest>, StorageError> {
    let Some(record) = RequestRecord::from_prefixed(row, prefix).map_err(map_error)? else {
        return Ok(None);
    };
    let reference: Option<String> = row
        .try_get(format!("{prefix}reference_number").as_str())
        .map_err(map_error)?;
    let number: Option<i32> = row
        .try_get(format!("{prefix}version_number").as_str())
        .map_err(map_error)?;
    let (Some(reference), Some(number)) = (reference, number) else {
        return Err(corrupt(
            "load_request",
            "the version of the request has no recipe",
        ));
    };
    Ok(Some(LinkedRequest {
        row: record.into_row()?,
        reference: ReferenceNumber::parse(&reference).map_err(|error| corrupt("recipe", error))?,
        version_number: u32::try_from(number).map_err(|error| corrupt("recipe_version", error))?,
    }))
}

/// Build what the editor knows about the loaded recipe from the columns `k_*`.
fn loaded_lookup(row: &PgRow) -> Result<LoadedLookup, StorageError> {
    let recipe: Option<Uuid> = row.try_get("k_recipe_id").map_err(map_error)?;
    if recipe.is_none() {
        return Ok(LoadedLookup::UnknownRecipe);
    }
    let hash: Option<String> = row.try_get("k_approved_sha256").map_err(map_error)?;
    let approved_sha256 = hash
        .as_deref()
        .map(Sha256::parse)
        .transpose()
        .map_err(|error| corrupt("recipe_version", error))?;
    Ok(LoadedLookup::Known { approved_sha256 })
}

/// Read the view of one machine with one statement.
pub(super) async fn machine_link(
    connection: &mut PgConnection,
    machine: MachineId,
) -> Result<MachineLinkView, StorageError> {
    let row = sqlx::query(MACHINE_LINK)
        .bind(*machine.as_uuid())
        .fetch_one(connection)
        .await
        .map_err(map_error)?;
    let read_at: OffsetDateTime = row.try_get("read_at").map_err(map_error)?;
    Ok(MachineLinkView {
        read_at: Timestamp::from(read_at),
        link: link_state(&row)?,
        active: request(&row, "a_")?,
        last_finished: request(&row, "f_")?,
        loaded_lookup: loaded_lookup(&row)?,
    })
}

/// Read the active request of one machine without a lock.
pub(super) async fn active_request(
    connection: &mut PgConnection,
    machine: MachineId,
) -> Result<Option<LinkedRequest>, StorageError> {
    let row = sqlx::query(ACTIVE_REQUEST)
        .bind(*machine.as_uuid())
        .fetch_optional(connection)
        .await
        .map_err(map_error)?;
    row.map(|row| request(&row, "a_"))
        .transpose()
        .map(Option::flatten)
}
