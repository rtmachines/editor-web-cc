//! Read port of `GetMachineLink` and of the load request by id (ADR-0227, design D6 and D7).

use async_trait::async_trait;
use recipe_domain::export::Sha256;
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::MachineId;
use recipe_domain::timestamp::Timestamp;

use super::{LinkStateRow, LoadRequestRow};
use crate::error::StorageError;

/// What the editor knows about the recipe that the adapter reports as loaded (ADR-0227 (z)).
///
/// The type solves one problem: the panel must tell "unknown recipe" from "other version", and a
/// bare `Option<Sha256>` cannot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadedLookup {
    /// The machine reports no loaded recipe, or no recipe of the machine has that reference.
    UnknownRecipe,
    /// A recipe of the machine has that reference.
    Known {
        /// The stored hash of its approved version, or `None` when it has none.
        approved_sha256: Option<Sha256>,
    },
}

/// The snapshot that `GetMachineLink` reads in one statement.
///
/// The type solves one problem: the link state, the active request, and the last finished request
/// must come from one snapshot, and the effective states need the time of that snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineLinkView {
    /// `now()` of the snapshot. The use case applies the effective-state rules at this time.
    pub read_at: Timestamp,
    /// The stored link state, or `None` when the machine has no row.
    pub link: Option<LinkStateRow>,
    /// The request in the stored state `pending` or `claimed`. The use case computes its effective state.
    pub active: Option<LoadRequestRow>,
    /// The last finished request of design D6 at `read_at`, also an overdue `pending` request.
    pub last_finished: Option<LoadRequestRow>,
    /// What the editor knows about the recipe in `link`.
    pub loaded_lookup: LoadedLookup,
}

/// Read port of the link panel and of the step before `RequestRecipeLoad`.
///
/// The port solves one problem: `GetMachineLink` and the read by id take no lock and write nothing.
/// They run in a `READ COMMITTED READ ONLY` transaction (`Isolation::ReadOnly`).
#[async_trait]
pub trait MachineLinkReads: Send {
    /// Read the link state, the active request, and the last finished request of one machine in one statement.
    async fn machine_link(&mut self, machine: MachineId) -> Result<MachineLinkView, StorageError>;

    /// Read one load request by its id (`RequestRecipeLoad`, before the pre-check). An unknown id gives `None`.
    async fn load_request(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<LoadRequestRow>, StorageError>;
}
