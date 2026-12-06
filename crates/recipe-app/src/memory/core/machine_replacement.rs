//! A replacement of the live machine of one code, for the race tests of the forms (ADR-0239).

use recipe_domain::plant::Machine;
use recipe_domain::timestamp::Timestamp;

use super::state::MemoryState;
use crate::memory::plant::insert_machine_rows;

/// The event that makes the replacement of [`MemoryStore::replace_machine_at`] run.
///
/// The number is the count of the event, starting at 1. The replacement runs just after that
/// event. The number 0 never fires.
///
/// [`MemoryStore::replace_machine_at`]: super::MemoryStore::replace_machine_at
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplaceTrigger {
    /// The n-th call of `machine_by_code` on any transaction. The call itself sees the old row.
    MachineRead(u32),
    /// The n-th successful commit of a unit of work. The commit itself keeps its writes.
    Commit(u32),
}

/// The kind of an event that the store counts for the replacement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReplaceEvent {
    /// A call of `machine_by_code`.
    MachineRead,
    /// A successful `finish` of a transaction.
    Commit,
}

/// A replacement that waits for its event.
#[derive(Debug)]
pub(super) struct MachineReplacement {
    event: ReplaceEvent,
    calls_left: u32,
    replacement: Machine,
}

impl MachineReplacement {
    /// Build a replacement, or return `None` when `trigger` has the number 0.
    pub(super) fn new(trigger: ReplaceTrigger, replacement: Machine) -> Option<Self> {
        let (event, calls_left) = match trigger {
            ReplaceTrigger::MachineRead(calls) => (ReplaceEvent::MachineRead, calls),
            ReplaceTrigger::Commit(calls) => (ReplaceEvent::Commit, calls),
        };
        (calls_left > 0).then_some(Self {
            event,
            calls_left,
            replacement,
        })
    }

    /// Count `event` and return the replacement when its event came the last time.
    fn count(mut self, event: ReplaceEvent) -> Result<Machine, Self> {
        if self.event == event {
            self.calls_left = self.calls_left.saturating_sub(1);
        }
        if self.calls_left == 0 {
            Ok(self.replacement)
        } else {
            Err(self)
        }
    }
}

/// Count `event` on `pending` and run the replacement on `state` when it is due.
///
/// The function archives the live machine with the code of the replacement at `now`. Then it
/// inserts the rows of the replacement. The slot stays empty after the run, so the replacement
/// fires once.
pub(super) fn run_due(
    pending: &mut Option<MachineReplacement>,
    event: ReplaceEvent,
    state: &mut MemoryState,
    now: Timestamp,
) {
    let Some(waiting) = pending.take() else {
        return;
    };
    match waiting.count(event) {
        Ok(replacement) => {
            for row in state.machines.values_mut() {
                if row.code == replacement.code() && row.archived_at.is_none() {
                    row.archived_at = Some(now);
                    row.updated_at = now;
                }
            }
            insert_machine_rows(state, &replacement, now);
        }
        Err(waiting) => *pending = Some(waiting),
    }
}
