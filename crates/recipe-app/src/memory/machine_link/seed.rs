//! Seed helper of the `load_request` table. It needs no transaction.

use crate::memory::MemoryStore;
use crate::ports::LoadRequestRow;

impl MemoryStore {
    /// Insert a `load_request` row into the committed state, without a constraint check.
    ///
    /// A fixture uses this method to prepare the state that a status report or a load command
    /// starts from. An existing row with the same id is replaced.
    pub fn seed_load_request(&self, row: &LoadRequestRow) {
        self.update_state(|state, _now| {
            state.load_requests.insert(row.id, row.clone());
        });
    }
}
