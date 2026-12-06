//! Seed helpers for the plant tables. They need no transaction.

use recipe_domain::plant::Machine;
#[cfg(test)]
use recipe_domain::plant::{MachineId, UnitId, UnitPath};
#[cfg(test)]
use recipe_domain::text::Text;
use recipe_domain::timestamp::Timestamp;

use crate::memory::rows::{MachineRow, UnitRow};
use crate::memory::{MemoryState, MemoryStore};

/// Insert the row of `machine` and the rows of its units into `state`, with `now` as the times.
pub(crate) fn insert_machine_rows(state: &mut MemoryState, machine: &Machine, now: Timestamp) {
    let row = MachineRow {
        id: machine.id(),
        code: machine.code(),
        name: machine.name().clone(),
        platform: machine.platform(),
        db_number: machine.db_number(),
        string_encoding: machine.string_encoding(),
        archived_at: machine.archived_at(),
        created_at: now,
        updated_at: now,
    };
    state.machines.insert(row.id, row);
    for unit in machine.units() {
        let row = UnitRow {
            id: unit.id(),
            machine: machine.id(),
            path: unit.path().clone(),
            name: unit.name().clone(),
            archived_at: unit.archived_at(),
            created_at: now,
            updated_at: now,
        };
        state.units.insert(row.id, row);
    }
}

impl MemoryStore {
    /// Insert a machine and all its units into the committed state, without a constraint check.
    ///
    /// The time of the clock is `created_at` and `updated_at` of every row. A fixture uses
    /// this method to prepare the state that a command starts from.
    pub fn seed_machine(&self, machine: &Machine) {
        self.update_state(|state, now| insert_machine_rows(state, machine, now));
    }

    /// Insert a unit row whose parent unit does not exist, so `machine_by_id` fails on the machine.
    ///
    /// A test uses it to prove that a read of the code alone does not build the unit tree.
    #[cfg(test)]
    pub(crate) fn seed_orphan_unit(&self, machine: MachineId, path: UnitPath) {
        self.update_state(|state, now| {
            let row = UnitRow {
                id: UnitId::from(uuid::Uuid::from_u128(u128::MAX)),
                machine,
                path,
                name: Text::parse("Orphan").unwrap(),
                archived_at: None,
                created_at: now,
                updated_at: now,
            };
            state.units.insert(row.id, row);
        });
    }
}
