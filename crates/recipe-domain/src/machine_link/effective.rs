//! Effective link state and effective load request state (`domain-model.md` section 2.5).
//!
//! Only queries and the pre-checks of the use cases call these functions. No write stores
//! `no_link` or the effective request state `unknown`.

use std::fmt;
use std::time::Duration;

use super::{LoadRequestId, LoadRequestState, MachineState};
use crate::timestamp::Timestamp;

/// The stored link state of one machine, as far as the freshness rule needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoredLinkState {
    /// The state of the last applied status report.
    pub state: MachineState,
    /// The time at which the editor applied that report (`machine_link_state.received_at`).
    pub received_at: Timestamp,
}

/// Effective link state of a machine (`domain-model.md` section 2.5).
///
/// The type solves one problem: `no_link` is not a stored `MachineState`, so the result of the
/// freshness rule needs its own type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectiveLinkState {
    /// The machine has no row or a stale row.
    NoLink,
    /// The row is fresh. The value is the state of the last report.
    Reported(MachineState),
}

impl EffectiveLinkState {
    /// Return the text form: `no_link` or the text of the reported state.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::NoLink => "no_link",
            Self::Reported(state) => state.as_str(),
        }
    }
}

impl fmt::Display for EffectiveLinkState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Tell whether a link row is stale (ADR-0227, D5).
///
/// A row is stale when `now` is equal to or later than `received_at + stale_after`. The value
/// `stale_after` is `machine_link.stale_after` (`reliability.md` 7.11). When the deadline is
/// beyond the range of [`Timestamp`], no `now` can reach it, so the row is fresh.
#[must_use]
pub fn is_link_stale(received_at: Timestamp, now: Timestamp, stale_after: Duration) -> bool {
    deadline_reached(received_at, stale_after, now)
}

/// Compute the effective link state of a machine from its stored row (ADR-0227, D5).
///
/// A machine without a row, or with a stale row, has no link. Otherwise the state is the
/// reported state.
#[must_use]
pub fn effective_link_state(
    stored: Option<StoredLinkState>,
    now: Timestamp,
    stale_after: Duration,
) -> EffectiveLinkState {
    match stored {
        Some(row) if !is_link_stale(row.received_at, now, stale_after) => {
            EffectiveLinkState::Reported(row.state)
        }
        _ => EffectiveLinkState::NoLink,
    }
}

/// Effective state of a load request (`domain-model.md` section 2.5).
///
/// The type solves one problem: `unknown` is computed from a deadline and is never stored, so
/// it is not a [`LoadRequestState`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EffectiveLoadRequestState {
    /// The request waits for the adapter, and its claim deadline is not reached.
    Pending,
    /// The adapter claimed the request, and its result deadline is not reached.
    Claimed,
    /// The adapter reported a successful load.
    Succeeded,
    /// The adapter reported a failed load.
    Failed,
    /// A person or the machine archive cancelled the request.
    Cancelled,
    /// The load did not start: a stored `Expired` request, or a `Pending` request at its claim
    /// deadline.
    Expired,
    /// A person released the claim after the result deadline.
    Released,
    /// The result did not come before the result deadline. The request still blocks the machine.
    Unknown,
}

impl EffectiveLoadRequestState {
    /// Return the text form.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Claimed => "claimed",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::Released => "released",
            Self::Unknown => "unknown",
        }
    }

    /// Tell whether the request is active: `pending`, `claimed`, or `unknown`.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        matches!(self, Self::Pending | Self::Claimed | Self::Unknown)
    }

    /// Tell whether the request is finished: every effective state that is not active.
    #[must_use]
    pub const fn is_finished(&self) -> bool {
        !self.is_active()
    }
}

impl fmt::Display for EffectiveLoadRequestState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The columns of a load request that decide its effective state and its finish time
/// (`data-model.md` section 3.20).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadRequestTimes {
    /// The primary key of the request.
    pub id: LoadRequestId,
    /// The stored state.
    pub state: LoadRequestState,
    /// The time of the request.
    pub requested_at: Timestamp,
    /// The time from which a `Pending` request is expired.
    pub claim_deadline: Timestamp,
    /// The time from which a `Claimed` request has an unknown result. Empty before the claim.
    pub result_deadline: Option<Timestamp>,
    /// The time of the first result. Set for `Succeeded` and `Failed`.
    pub reported_at: Option<Timestamp>,
    /// The time of the move to `Cancelled` or to a stored `Expired`.
    pub ended_at: Option<Timestamp>,
    /// The time of the release. Set for `Released`.
    pub released_at: Option<Timestamp>,
}

impl LoadRequestTimes {
    /// Compute the effective state at `now` (`domain-model.md` section 2.5).
    ///
    /// A `Pending` request is `Expired` from its `claim_deadline`. A `Claimed` request is
    /// `Unknown` from its `result_deadline`. A deadline is reached when `now` is equal to or
    /// later than it. Every other state is its own effective state. A `Claimed` row without a
    /// `result_deadline` breaks I27 and stays `Claimed`.
    #[must_use]
    pub fn effective_state(&self, now: Timestamp) -> EffectiveLoadRequestState {
        match self.state {
            LoadRequestState::Pending if now >= self.claim_deadline => {
                EffectiveLoadRequestState::Expired
            }
            LoadRequestState::Pending => EffectiveLoadRequestState::Pending,
            LoadRequestState::Claimed => match self.result_deadline {
                Some(deadline) if now >= deadline => EffectiveLoadRequestState::Unknown,
                _ => EffectiveLoadRequestState::Claimed,
            },
            LoadRequestState::Succeeded => EffectiveLoadRequestState::Succeeded,
            LoadRequestState::Failed => EffectiveLoadRequestState::Failed,
            LoadRequestState::Cancelled => EffectiveLoadRequestState::Cancelled,
            LoadRequestState::Expired => EffectiveLoadRequestState::Expired,
            LoadRequestState::Released => EffectiveLoadRequestState::Released,
        }
    }

    /// Return the finish time at `now`, or `None` when the request is active.
    ///
    /// The finish time is `reported_at` for `Succeeded` and `Failed`, `ended_at` for `Cancelled`
    /// and a stored `Expired`, and `released_at` for `Released`. For a `Pending` request in the
    /// effective state `Expired`, it is the `claim_deadline`. A finished request whose time
    /// column is empty breaks I27 and also gives `None`.
    #[must_use]
    pub fn finished_at(&self, now: Timestamp) -> Option<Timestamp> {
        match self.state {
            LoadRequestState::Pending => (self.effective_state(now)
                == EffectiveLoadRequestState::Expired)
                .then_some(self.claim_deadline),
            LoadRequestState::Claimed => None,
            LoadRequestState::Succeeded | LoadRequestState::Failed => self.reported_at,
            LoadRequestState::Cancelled | LoadRequestState::Expired => self.ended_at,
            LoadRequestState::Released => self.released_at,
        }
    }
}

/// Return the last finished request of a machine at `now`, or `None` when none is finished.
///
/// The last finished request has the latest finish time. A tie takes the later `requested_at`,
/// then the higher [`LoadRequestId`] (`domain-model.md` section 2.5).
#[must_use]
pub fn last_finished_request<'a>(
    requests: impl IntoIterator<Item = &'a LoadRequestTimes>,
    now: Timestamp,
) -> Option<&'a LoadRequestTimes> {
    requests
        .into_iter()
        .filter_map(|request| request.finished_at(now).map(|finished| (finished, request)))
        .max_by_key(|(finished, request)| (*finished, request.requested_at, *request.id.as_uuid()))
        .map(|(_, request)| request)
}

/// Tell whether `now` is equal to or later than `start + after`.
///
/// A sum beyond the range of [`Timestamp`] gives `false`, because no representable `now` can
/// reach it.
fn deadline_reached(start: Timestamp, after: Duration, now: Timestamp) -> bool {
    let deadline = time::Duration::try_from(after)
        .ok()
        .and_then(|span| start.as_offset_date_time().checked_add(span));
    deadline.is_some_and(|deadline| *now.as_offset_date_time() >= deadline)
}

#[cfg(test)]
mod tests;
