//! In-memory `MachineLinkReads` (task 3.3 of `machine-link`, design D6 and D7).
//!
//! The reads take no lock and write nothing. They see the copy of the state of the transaction.

use async_trait::async_trait;
use recipe_domain::machine_link::{LoadRequestId, LoadRequestTimes, last_finished_request};
use recipe_domain::plant::MachineId;
use recipe_domain::recipe::VersionStatus;

use super::requests::is_active;
use crate::error::StorageError;
use crate::memory::{MemoryState, MemoryTransaction};
use crate::ports::{
    LinkStateRow, LinkedRequest, LoadRequestRow, LoadedLookup, LoadedRecipe, MachineLinkReads,
    MachineLinkView,
};

/// Return what the editor knows about the recipe that the adapter reports as loaded (ADR-0227 (z)).
fn lookup(state: &MemoryState, machine: MachineId, link: Option<&LinkStateRow>) -> LoadedLookup {
    let Some(LoadedRecipe { reference, .. }) = link.and_then(|row| row.loaded.as_ref()) else {
        return LoadedLookup::UnknownRecipe;
    };
    let Some(recipe) = state
        .recipes
        .values()
        .find(|recipe| recipe.machine == machine && recipe.reference == *reference)
    else {
        return LoadedLookup::UnknownRecipe;
    };
    let approved_sha256 = state
        .versions
        .values()
        .find(|version| {
            version.recipe == recipe.id
                && version.status == VersionStatus::Approved
                && version.deleted_at.is_none()
        })
        .and_then(|version| version.content_sha256);
    LoadedLookup::Known { approved_sha256 }
}

/// Pair a request with the reference number and the number of its version, as the join of the
/// PostgreSQL read does. The foreign keys make a missing recipe or version an invariant breach.
pub(super) fn linked(
    state: &MemoryState,
    row: &LoadRequestRow,
) -> Result<LinkedRequest, StorageError> {
    let version = state
        .versions
        .get(&row.version)
        .ok_or_else(|| StorageError::invariant("a load request names no version"))?;
    let recipe = state
        .recipes
        .get(&version.recipe)
        .ok_or_else(|| StorageError::invariant("a version of a load request has no recipe"))?;
    Ok(LinkedRequest {
        row: row.clone(),
        reference: recipe.reference.clone(),
        version_number: version.number,
    })
}

#[async_trait]
impl MachineLinkReads for MemoryTransaction {
    async fn machine_link(&mut self, machine: MachineId) -> Result<MachineLinkView, StorageError> {
        let read_at = self.now();
        let state = self.state();
        let link = state.link_states.get(&machine).cloned();
        let rows: Vec<&LoadRequestRow> = state
            .load_requests
            .values()
            .filter(|row| row.machine == machine)
            .collect();
        let active = rows
            .iter()
            .find(|row| is_active(row))
            .map(|row| linked(state, row))
            .transpose()?;
        let times: Vec<LoadRequestTimes> = rows.iter().map(|row| row.times()).collect();
        let last_finished = last_finished_request(&times, read_at)
            .and_then(|found| rows.iter().find(|row| row.id == found.id))
            .map(|row| linked(state, row))
            .transpose()?;
        Ok(MachineLinkView {
            read_at,
            loaded_lookup: lookup(state, machine, link.as_ref()),
            link,
            active,
            last_finished,
        })
    }

    async fn load_request(
        &mut self,
        id: LoadRequestId,
    ) -> Result<Option<LoadRequestRow>, StorageError> {
        Ok(self.state().load_requests.get(&id).cloned())
    }
}
