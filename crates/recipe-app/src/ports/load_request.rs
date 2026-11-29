//! Port of the `load_request` rows in one transaction (`data-model.md` section 3.20, ADR-0227, design D6 and D7).

use std::time::Duration;

use async_trait::async_trait;
use recipe_domain::export::Sha256;
use recipe_domain::identity::UserId;
use recipe_domain::machine_link::{
    LoadFailureReason, LoadRequestId, LoadRequestState, LoadRequestTimes, VendorCode, WrittenExtent,
};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::{RecipeId, RecipeVersionId};
use recipe_domain::timestamp::Timestamp;

use super::{LinkStateRow, LinkedRequest, Locked, RowImage};
use crate::error::StorageError;

/// The parsed body of a result that the adapter sent (ADR-0227 D8).
///
/// The type solves one problem: a repeated result compares its parsed body with the received body,
/// not with the stored outcome, so the row keeps both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadResultBody {
    /// The adapter reports a load that it verified.
    Succeeded {
        /// The hash that the adapter reports.
        content_sha256: Sha256,
    },
    /// The adapter reports a failed load. The body holds no free text.
    Failed {
        /// One of the eight reasons of the adapter.
        reason: LoadFailureReason,
        /// How much of the version the adapter wrote.
        written: WrittenExtent,
        /// The error code of the PLC or of its protocol library.
        vendor_code: Option<VendorCode>,
    },
}

/// The outcome that the editor stores for a result.
///
/// The type solves one problem: a `Succeeded` body with another hash becomes `Failed` with
/// `HashMismatch`, so the stored outcome can differ from the received body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredOutcome {
    /// The load succeeded and the hash matches the request.
    Succeeded,
    /// The load failed. `reason` can be `HashMismatch`.
    Failed {
        /// The reason of the failure.
        reason: LoadFailureReason,
        /// How much of the version the adapter wrote.
        written: WrittenExtent,
    },
}

/// A row of `load_request`.
///
/// The type solves one problem: the use cases and the audit images need every column, and one
/// struct names each of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadRequestRow {
    /// The primary key. The load form gives it.
    pub id: LoadRequestId,
    /// The machine of the request.
    pub machine: MachineId,
    /// The approved version that the request loads.
    pub version: RecipeVersionId,
    /// The hash of that version at the time of the request.
    pub content_sha256: Sha256,
    /// The person who made the request.
    pub requested_by: UserId,
    /// The time of the request.
    pub requested_at: Timestamp,
    /// `requested_at + machine_link.claim_timeout`.
    pub claim_deadline: Timestamp,
    /// The stored state.
    pub state: LoadRequestState,
    /// The account that claimed the request.
    pub claimed_by: Option<UserId>,
    /// The time of the claim.
    pub claimed_at: Option<Timestamp>,
    /// The deadline of the result. A lease moves it.
    pub result_deadline: Option<Timestamp>,
    /// The time of the move to `Cancelled` or to a stored `Expired`.
    pub ended_at: Option<Timestamp>,
    /// The person who released the request.
    pub released_by: Option<UserId>,
    /// The time of the release.
    pub released_at: Option<Timestamp>,
    /// The time of the first result.
    pub reported_at: Option<Timestamp>,
    /// The parsed body of the first result.
    pub received: Option<LoadResultBody>,
    /// The outcome that the editor stored for that result.
    pub outcome: Option<StoredOutcome>,
}

impl LoadRequestRow {
    /// Return the columns that decide the effective state and the finish time.
    #[must_use]
    pub fn times(&self) -> LoadRequestTimes {
        LoadRequestTimes {
            id: self.id,
            state: self.state,
            requested_at: self.requested_at,
            claim_deadline: self.claim_deadline,
            result_deadline: self.result_deadline,
            reported_at: self.reported_at,
            ended_at: self.ended_at,
            released_at: self.released_at,
        }
    }
}

/// The values of a new `pending` request (`RequestRecipeLoad`).
///
/// The store sets `requested_at` from the time of the transaction and
/// `claim_deadline = requested_at + claim_timeout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewLoadRequest {
    /// The `load_request_id` of the form. It becomes the primary key.
    pub id: LoadRequestId,
    /// The machine of the request.
    pub machine: MachineId,
    /// The approved version.
    pub version: RecipeVersionId,
    /// The `content_sha256` of that version.
    pub content_sha256: Sha256,
    /// The person who makes the request.
    pub requested_by: UserId,
    /// `machine_link.claim_timeout`.
    pub claim_timeout: Duration,
}

/// The answer of `LoadRequestRepository::insert_request`.
///
/// The type solves one problem: `INSERT ... ON CONFLICT (id) DO NOTHING` either inserts or finds
/// a stored row, and the use case applies rule 1 or 2 to the stored row (design D7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InsertedLoad {
    /// The insert stored the request.
    Inserted {
        /// The new row.
        row: LoadRequestRow,
        /// The image of the new row for `RecipeLoadRequested`.
        after: RowImage,
    },
    /// The id exists. The row is the stored one, and the insert wrote nothing.
    Existing(LoadRequestRow),
}

/// The answer of `LoadRequestRepository::claim_request`.
///
/// The type solves one problem: the answer of the claim must carry the `result_deadline` that the
/// statement stored, not a value that the use case computes again. The row holds that value and
/// the image is the after image for `RecipeLoadClaimed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimedLoad {
    /// The row that the claim wrote.
    pub row: LoadRequestRow,
    /// The image of that row for `RecipeLoadClaimed`.
    pub after: RowImage,
}

/// Repository of the `load_request` rows and of the reads that the load commands need.
///
/// The port solves one problem: the five load commands need the locks, the writes, and the row
/// images of design D7 without a database in the use case. A lock method returns the locked
/// state with the row image before the change. A write method returns the image after the change.
/// A read method takes no lock. The lock order is `machine`, `recipe`, `recipe_version`, then
/// `machine_link_state`, then `load_request` (ADR-0227 (bt)).
#[async_trait]
pub trait LoadRequestRepository: Send {
    /// Return `now()` of the transaction (`data-model.md` section 1.1).
    ///
    /// Every deadline rule of the use cases compares with this time, not with the clock of the process.
    async fn transaction_time(&mut self) -> Result<Timestamp, StorageError>;

    /// Read the link state of a machine without a lock (`RequestRecipeLoad` rule 5).
    async fn link_state(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LinkStateRow>, StorageError>;

    /// Take `recipe FOR KEY SHARE` and tell whether the recipe exists (`RequestRecipeLoad`).
    ///
    /// The command changes no recipe row, so it takes no stronger lock (ADR-0227 (bt)).
    async fn lock_recipe_key_share(&mut self, recipe: RecipeId) -> Result<bool, StorageError>;

    /// Take `load_request FOR UPDATE` for the request of `machine` in the stored state `pending` or
    /// `claimed` (`RequestRecipeLoad`, `ArchiveMachine`). No such request gives `None`.
    async fn lock_active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError>;

    /// Take `load_request FOR UPDATE` for one request, in any stored state. An unknown id gives `None`.
    async fn lock_request(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError>;

    /// Take `load_request FOR UPDATE` for one request of `machine`, in any stored state.
    ///
    /// An unknown id and the id of a request of another machine both give `None`, and the other
    /// row stays unlocked (`CancelRecipeLoad`, `ReleaseRecipeLoad`, rule 1).
    async fn lock_machine_request(
        &mut self,
        machine: MachineId,
        id: LoadRequestId,
    ) -> Result<Option<Locked<LoadRequestRow>>, StorageError>;

    /// Read the request of `machine` in the stored state `pending` or `claimed` without a lock.
    ///
    /// The answer names the reference number and the version number of the request, as the panel
    /// read does. The read touches no other request of the machine. `CancelRecipeLoad` and
    /// `ReleaseRecipeLoad` read it after their change for the command result (D10).
    async fn active_request(
        &mut self,
        machine: MachineId,
    ) -> Result<Option<LinkedRequest>, StorageError>;

    /// Run `INSERT load_request ... ON CONFLICT (id) DO NOTHING` (`RequestRecipeLoad`).
    ///
    /// A second active request of the machine gives `Duplicate` with the partial unique index.
    async fn insert_request(&mut self, new: &NewLoadRequest) -> Result<InsertedLoad, StorageError>;

    /// Move a `pending` request to `expired` and set `ended_at` (`RequestRecipeLoad`, `ArchiveMachine`).
    async fn expire_request(&mut self, id: LoadRequestId) -> Result<RowImage, StorageError>;

    /// Move a `pending` request to `cancelled` and set `ended_at` (`CancelRecipeLoad`, `ArchiveMachine`).
    async fn cancel_request(&mut self, id: LoadRequestId) -> Result<RowImage, StorageError>;

    /// Move a `pending` request to `claimed` by `by` (`ClaimLoadRequest`).
    ///
    /// The statement sets `claimed_by`, `claimed_at`, and `result_deadline = now() + result_timeout`.
    /// The answer holds the written row, so the caller reads the stored `result_deadline` from it.
    async fn claim_request(
        &mut self,
        id: LoadRequestId,
        by: UserId,
        result_timeout: Duration,
    ) -> Result<ClaimedLoad, StorageError>;

    /// Move a `claimed` request to `released` and set `released_by` and `released_at` (`ReleaseRecipeLoad`).
    async fn release_request(
        &mut self,
        id: LoadRequestId,
        by: UserId,
    ) -> Result<RowImage, StorageError>;

    /// Store the first result of a `claimed` or `released` request (`ReportLoadResult`).
    ///
    /// The statement sets `reported_at`, the received body, `reason`, and `written`. It moves the
    /// state to `succeeded` or `failed` after `stored`. A released request keeps `released_by` and
    /// `released_at`.
    async fn record_result(
        &mut self,
        id: LoadRequestId,
        received: &LoadResultBody,
        stored: &StoredOutcome,
    ) -> Result<RowImage, StorageError>;
}
