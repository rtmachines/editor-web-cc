//! In-memory `MachineLinkStore` (task 3.2 of `machine-link`, design D5 and D6).
//!
//! The adapter follows the row `ReportMachineState` of `data-model.md` section 6. It works on a
//! copy of the two tables and replaces them only at the end, so an error leaves no partial write.

use std::time::Duration;

use async_trait::async_trait;
use recipe_domain::machine_link::{
    EffectiveLoadRequestState, LoadRequestId, LoadRequestState, is_link_stale,
};
use recipe_domain::plant::MachineId;
use recipe_domain::timestamp::Timestamp;

use crate::error::StorageError;
use crate::memory::{JournalEntry, Lock, LockMode, MemoryState, MemoryStore};
use crate::ports::{
    EntryOutcome, EntryRefusal, EntryResult, Isolation, LinkPolicy, LinkStateRow, LoadRequestRow,
    MachineLinkStore, OpenRequest, StatusEntry, StatusReport,
};

/// The table name that the journal records for a machine lock.
const MACHINE_TABLE: &str = "machine";

/// What the lookup of the machine code found.
#[derive(Clone, Copy)]
enum Target {
    /// A live machine. The report locks it and runs its steps.
    Live(MachineId),
    /// No live machine. The entry changes nothing.
    Missing(EntryRefusal),
}

/// One entry of the report with the facts that the steps collect.
struct Slot<'a> {
    entry: &'a StatusEntry,
    target: Target,
    /// The reason that the run rule refused the entry. `None` for an applied entry.
    refusal: Option<EntryRefusal>,
    /// The `claim` of the entry when it names no claimed request of the account.
    claim_lost: Option<LoadRequestId>,
}

/// The two tables that a report changes.
struct Tables {
    links: std::collections::BTreeMap<MachineId, LinkStateRow>,
    requests: std::collections::HashMap<LoadRequestId, LoadRequestRow>,
    /// The requests that a lease updated. The trigger `load_request_set_updated_at` moves their `updated_at`.
    leased: Vec<LoadRequestId>,
}

/// Return `instant + span`. The result stops at the largest instant on overflow.
pub(super) fn after(instant: Timestamp, span: Duration) -> Timestamp {
    let span = time::Duration::try_from(span).unwrap_or(time::Duration::MAX);
    Timestamp::from(instant.as_offset_date_time().saturating_add(span))
}

/// Tell whether `row` is a request of `machine` in the stored state `claimed` by `account`.
fn holds_claim(
    row: &LoadRequestRow,
    machine: MachineId,
    account: recipe_domain::identity::UserId,
) -> bool {
    row.machine == machine
        && row.state == LoadRequestState::Claimed
        && row.claimed_by == Some(account)
}

/// Find the machine of an entry: a live one first, then an archived one.
fn resolve(state: &MemoryState, entry: &StatusEntry) -> Target {
    let mut archived = false;
    for row in state
        .machines
        .values()
        .filter(|row| row.code == entry.machine)
    {
        if row.archived_at.is_none() {
            return Target::Live(row.id);
        }
        archived = true;
    }
    Target::Missing(if archived {
        EntryRefusal::ArchivedMachine
    } else {
        EntryRefusal::UnknownMachine
    })
}

/// Run the run rule and write the row of the link state. A refused entry gets its reason.
fn upsert(
    links: &mut std::collections::BTreeMap<MachineId, LinkStateRow>,
    machine: MachineId,
    slot: &mut Slot<'_>,
    (report, now, policy): (&StatusReport, Timestamp, &LinkPolicy),
) {
    let stored = links.get(&machine);
    if let Some(row) = stored {
        let same = row.run_id == report.run_id && row.reported_by == report.account;
        let applies = if same {
            report.seq > row.seq
        } else {
            is_link_stale(row.received_at, now, policy.stale_after)
        };
        if !applies {
            slot.refusal = Some(if same {
                EntryRefusal::StaleSeq
            } else {
                EntryRefusal::OtherRun
            });
            return;
        }
    }
    let received_at = stored.map_or(now, |row| row.received_at.max(now));
    links.insert(
        machine,
        LinkStateRow {
            machine,
            state: slot.entry.state,
            run_id: report.run_id,
            seq: report.seq,
            loaded: slot.entry.loaded.clone(),
            reported_by: report.account,
            received_at,
        },
    );
}

/// Run the lease of an applied entry, or read `claim_lost` of a refused entry.
///
/// The lease is an `UPDATE` in PostgreSQL, also when the later deadline stays. So every applied
/// lease counts as a write of the row.
fn lease(
    tables: &mut Tables,
    machine: MachineId,
    slot: &mut Slot<'_>,
    (report, now, policy): (&StatusReport, Timestamp, &LinkPolicy),
) {
    let Some(claim) = slot.entry.claim else {
        return;
    };
    let named = tables
        .requests
        .get_mut(&claim)
        .filter(|row| holds_claim(row, machine, report.account));
    match named {
        None => slot.claim_lost = Some(claim),
        Some(row) if slot.refusal.is_none() => {
            let leased = after(now, policy.result_timeout);
            row.result_deadline = Some(row.result_deadline.map_or(leased, |old| old.max(leased)));
            tables.leased.push(claim);
        }
        Some(_) => {}
    }
}

/// Build the answer of a request: the reference and the number come from its version.
fn open_request(
    state: &MemoryState,
    row: &LoadRequestRow,
    entry: &StatusEntry,
) -> Result<OpenRequest, StorageError> {
    let version = state
        .versions
        .get(&row.version)
        .ok_or_else(|| StorageError::invariant("a load request names a missing version"))?;
    let recipe = state
        .recipes
        .get(&version.recipe)
        .ok_or_else(|| StorageError::invariant("a version names a missing recipe"))?;
    Ok(OpenRequest {
        id: row.id,
        machine: entry.machine,
        reference: recipe.reference.clone(),
        version: version.number,
        content_sha256: row.content_sha256,
        result_deadline: row.result_deadline,
    })
}

/// Read `pending` and `claimed` of an applied entry.
fn applied_result(
    state: &MemoryState,
    tables: &Tables,
    (machine, slot): (MachineId, &Slot<'_>),
    (report, now): (&StatusReport, Timestamp),
) -> Result<EntryResult, StorageError> {
    let pending = tables.requests.values().find(|row| {
        row.machine == machine
            && matches!(
                row.times().effective_state(now),
                EffectiveLoadRequestState::Pending
            )
    });
    let claimed = tables
        .requests
        .values()
        .find(|row| holds_claim(row, machine, report.account));
    Ok(EntryResult::Applied {
        pending: pending
            .map(|row| open_request(state, row, slot.entry))
            .transpose()?,
        claimed: claimed
            .map(|row| open_request(state, row, slot.entry))
            .transpose()?,
        claim_lost: slot.claim_lost,
    })
}

/// Build the outcome of one entry after the writes of the report.
fn entry_outcome(
    state: &MemoryState,
    tables: &Tables,
    slot: &Slot<'_>,
    (report, now): (&StatusReport, Timestamp),
) -> Result<EntryOutcome, StorageError> {
    let result = match (slot.target, slot.refusal) {
        (Target::Missing(reason), _) => EntryResult::Refused {
            reason,
            claim_lost: None,
        },
        (Target::Live(_), Some(reason)) => EntryResult::Refused {
            reason,
            claim_lost: slot.claim_lost,
        },
        (Target::Live(id), None) => applied_result(state, tables, (id, slot), (report, now))?,
    };
    Ok(EntryOutcome {
        machine: slot.entry.machine,
        result,
    })
}

/// Add the `machine FOR SHARE` locks of the live entries to the journal, in the order of `id`.
fn journal_machine_locks(journal: &mut Vec<JournalEntry>, live: &[(MachineId, &mut Slot<'_>)]) {
    for (id, _) in live {
        journal.push(JournalEntry::Lock(Lock {
            table: MACHINE_TABLE,
            mode: LockMode::ForShare,
            key: id.to_string(),
        }));
    }
}

/// Run one report on the committed state.
fn record(
    state: &mut MemoryState,
    now: Timestamp,
    journal: &mut Vec<JournalEntry>,
    report: &StatusReport,
    policy: &LinkPolicy,
) -> Result<Vec<EntryOutcome>, StorageError> {
    let mut slots: Vec<Slot<'_>> = report
        .entries
        .iter()
        .map(|entry| Slot {
            entry,
            target: resolve(state, entry),
            refusal: None,
            claim_lost: None,
        })
        .collect();
    let mut tables = Tables {
        links: state.link_states.clone(),
        requests: state.load_requests.clone(),
        leased: Vec::new(),
    };
    let context = (report, now, policy);
    let mut live: Vec<(MachineId, &mut Slot<'_>)> = slots
        .iter_mut()
        .filter_map(|slot| match slot.target {
            Target::Live(id) => Some((id, slot)),
            Target::Missing(_) => None,
        })
        .collect();
    live.sort_by_key(|(id, _)| *id);
    journal_machine_locks(journal, &live);
    for (id, slot) in &mut live {
        upsert(&mut tables.links, *id, slot, context);
    }
    for (id, slot) in &mut live {
        lease(&mut tables, *id, slot, context);
    }
    let outcomes = slots
        .iter()
        .map(|slot| entry_outcome(state, &tables, slot, (report, now)))
        .collect::<Result<Vec<_>, StorageError>>()?;
    state.link_states = tables.links;
    state.load_requests = tables.requests;
    for id in tables.leased {
        state.load_request_updated.insert(id, now);
    }
    Ok(outcomes)
}

#[async_trait]
impl MachineLinkStore for MemoryStore {
    async fn record(
        &self,
        report: &StatusReport,
        policy: &LinkPolicy,
    ) -> Result<Vec<EntryOutcome>, StorageError> {
        self.pool_transaction(Isolation::ReadCommitted, |state, now, journal| {
            record(state, now, journal, report, policy)
        })?
    }
}
