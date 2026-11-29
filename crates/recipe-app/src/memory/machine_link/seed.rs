//! Seed helper of the `load_request` table. It needs no transaction.

use super::requests::is_active;
use crate::memory::MemoryStore;
use crate::ports::LoadRequestRow;

impl MemoryStore {
    /// Insert a `load_request` row into the committed state and tell whether it is stored.
    ///
    /// A fixture uses this method to prepare the state that a status report or a load command
    /// starts from. An existing row with the same id is replaced. The method keeps the partial
    /// unique index of `data-model.md` section 3.20: a second active row of one machine is not
    /// stored, and the method returns `false`. Every other constraint is not checked.
    pub fn seed_load_request(&self, row: &LoadRequestRow) -> bool {
        self.update_state(|state, _now| {
            let blocked = is_active(row)
                && state.load_requests.values().any(|stored| {
                    stored.id != row.id && stored.machine == row.machine && is_active(stored)
                });
            if !blocked {
                state.load_requests.insert(row.id, row.clone());
            }
            !blocked
        })
    }
}
