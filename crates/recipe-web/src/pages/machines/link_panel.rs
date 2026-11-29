//! The status part of the link panel of the machine page (design D10, ADR-0227 (be) and (bf),
//! `design-system.md` sections 9 and 10.15).
//!
//! The module solves one problem: the template of the status part must show each state as a badge
//! with an icon and a word, and it must not build a text key or choose a color. The view model here
//! maps each state to its word key, its icon, and its badge class with an exhaustive `match`. The
//! class of a state is `badge-` and the word key, for example `badge-link-state-running`. The
//! template only prints the result, so no state shows by color alone.

use recipe_app::machine_link::{LinkRequest, LoadedComparison, MachineLinkStatus};
use recipe_app::ports::{LoadResultBody, LoadedRecipe, StoredOutcome};
use recipe_domain::machine_link::{
    EffectiveLinkState, EffectiveLoadRequestState, LoadFailureReason, MachineState, WrittenExtent,
};
use recipe_domain::plant::MachineId;

use crate::pages::render::instant;
use crate::pages::texts::Texts;

/// One state of the panel as a badge: the class, the icon, and the word.
///
/// The type solves one problem: a state never shows by color alone, so the class, the icon, and
/// the word always travel together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StateBadge {
    pub(crate) class: &'static str,
    pub(crate) icon: &'static str,
    pub(crate) word: String,
}

impl StateBadge {
    /// Build the badge of a row of `design-system.md` section 9: the word key, the icon, and the class.
    fn new(t: Texts<'_>, (key, icon, class): (&'static str, &'static str, &'static str)) -> Self {
        Self {
            class,
            icon,
            word: t.get(key),
        }
    }
}

/// Return the row of the effective link state in section 9: the word key, the icon, and the class.
const fn link_state_row(state: EffectiveLinkState) -> (&'static str, &'static str, &'static str) {
    match state {
        EffectiveLinkState::NoLink => (
            "link-state-no-link",
            "user-inactive",
            "badge-link-state-no-link",
        ),
        EffectiveLinkState::Reported(MachineState::ReadyForChangeover) => (
            "link-state-ready-for-changeover",
            "alert-success",
            "badge-link-state-ready-for-changeover",
        ),
        EffectiveLinkState::Reported(MachineState::Running) => (
            "link-state-running",
            "status-approved",
            "badge-link-state-running",
        ),
        EffectiveLinkState::Reported(MachineState::Stopped) => (
            "link-state-stopped",
            "diff-limit",
            "badge-link-state-stopped",
        ),
        EffectiveLinkState::Reported(MachineState::Fault) => {
            ("link-state-fault", "alert-error", "badge-link-state-fault")
        }
    }
}

/// Build the badge of an effective link state.
///
/// The function solves one problem: the template must not choose the class of a link state, so the
/// view model maps the state to its word, icon, and class here.
pub(crate) fn link_state_badge(t: Texts<'_>, state: EffectiveLinkState) -> StateBadge {
    StateBadge::new(t, link_state_row(state))
}

/// Return the row of the effective request state in section 9.
const fn request_state_row(
    state: EffectiveLoadRequestState,
) -> (&'static str, &'static str, &'static str) {
    match state {
        EffectiveLoadRequestState::Pending => (
            "load-state-pending",
            "alert-info",
            "badge-load-state-pending",
        ),
        EffectiveLoadRequestState::Claimed => (
            "load-state-claimed",
            "alert-info",
            "badge-load-state-claimed",
        ),
        EffectiveLoadRequestState::Unknown => (
            "load-state-unknown",
            "alert-warning",
            "badge-load-state-unknown",
        ),
        EffectiveLoadRequestState::Succeeded => (
            "load-state-succeeded",
            "alert-success",
            "badge-load-state-succeeded",
        ),
        EffectiveLoadRequestState::Failed => (
            "load-state-failed",
            "alert-error",
            "badge-load-state-failed",
        ),
        EffectiveLoadRequestState::Cancelled => (
            "load-state-cancelled",
            "user-inactive",
            "badge-load-state-cancelled",
        ),
        EffectiveLoadRequestState::Expired => (
            "load-state-expired",
            "user-inactive",
            "badge-load-state-expired",
        ),
        EffectiveLoadRequestState::Released => (
            "load-state-released",
            "user-inactive",
            "badge-load-state-released",
        ),
    }
}

/// Build the badge of an effective request state.
///
/// The function solves one problem: the link panel and the answer of the load route must show the
/// same state with the same word, icon, and class, so both call this one function.
pub(crate) fn request_state_badge(t: Texts<'_>, state: EffectiveLoadRequestState) -> StateBadge {
    StateBadge::new(t, request_state_row(state))
}

/// Return the row of the comparison of the loaded recipe in section 9.
const fn loaded_row(comparison: LoadedComparison) -> (&'static str, &'static str, &'static str) {
    match comparison {
        LoadedComparison::ApprovedVersion => (
            "link-loaded-approved",
            "status-approved",
            "badge-link-loaded-approved",
        ),
        LoadedComparison::OtherVersion => (
            "link-loaded-other",
            "alert-warning",
            "badge-link-loaded-other",
        ),
        LoadedComparison::UnknownRecipe => (
            "link-loaded-unknown",
            "alert-warning",
            "badge-link-loaded-unknown",
        ),
    }
}

/// Build the badge of the comparison of the loaded recipe.
pub(crate) fn loaded_badge(t: Texts<'_>, comparison: LoadedComparison) -> StateBadge {
    StateBadge::new(t, loaded_row(comparison))
}

/// The loaded recipe that the adapter reports, with the badge of its comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LoadedView {
    pub(super) reference: String,
    pub(super) version: String,
    pub(super) comparison: StateBadge,
}

/// The failure line of a failed load request: two words and an optional number.
///
/// The type solves one problem: the body of a result holds no free text (R38, A55), so the panel
/// shows the reason and the extent as words of the bundle and the vendor code as a number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FailureView {
    pub(super) reason: String,
    pub(super) written: String,
    /// The error code of the PLC or of its protocol library. The page shows it in `--font-mono`.
    pub(super) vendor_code: Option<String>,
}

/// A load request of the panel: the badge of its state, the reference number, and the version number.
///
/// The type solves one problem: `design-system.md` section 10.15 names a request by its state, its
/// reference number, and its version number, and the two numbers use `--font-mono`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RequestView {
    pub(super) state: StateBadge,
    pub(super) reference: String,
    pub(super) version: String,
    /// The reason, the extent, and the vendor code. Only a `Failed` request has them.
    pub(super) failure: Option<FailureView>,
}

/// The `id` of the status part of the link panel.
///
/// The poll of the panel sets it as `HX-Target`. The session layer and the poll handler read it
/// from here, so the text exists once (`api.md` section 7.2).
pub(crate) const LINK_PANEL_ID: &str = "machine-link-panel";

/// The status part `#machine-link-panel` of one live machine.
///
/// The type solves one problem: the machine page and the answer to a poll show the same element,
/// so one view model feeds one template. The type holds only text, so the template needs no
/// bundle lookup and no state rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkPanel {
    pub(super) machine_id: String,
    pub(super) state: StateBadge,
    pub(super) last_report: Option<String>,
    pub(super) loaded: Option<LoadedView>,
    pub(super) active: Option<RequestView>,
    pub(super) last_finished: Option<RequestView>,
    pub(super) rendered_at: String,
    /// The text that asks the person to reload the page, or `None` when the part needs no hint.
    pub(super) reload_hint: Option<String>,
}

impl LinkPanel {
    /// Build the status part of `machine` from the snapshot of `GetMachineLink`.
    ///
    /// With `reload_hint`, the part also asks the person to reload the page (`link_actions`).
    pub(crate) fn new(
        t: Texts<'_>,
        machine: MachineId,
        status: &MachineLinkStatus,
        reload_hint: bool,
    ) -> Self {
        let loaded = status.loaded.and_then(|comparison| {
            let recipe = status.link.as_ref().and_then(|link| link.loaded.as_ref())?;
            Some(loaded_view(t, recipe, comparison))
        });
        Self {
            machine_id: machine.to_string(),
            state: link_state_badge(t, status.state),
            last_report: status.link.as_ref().map(|link| instant(&link.received_at)),
            loaded,
            active: status
                .active
                .as_ref()
                .map(|request| request_badge(t, request)),
            last_finished: status
                .last_finished
                .as_ref()
                .map(|request| request_badge(t, request)),
            rendered_at: instant(&status.read_at),
            reload_hint: reload_hint.then(|| t.get("link-panel-reload-hint")),
        }
    }
}

/// Return the key of the word of a failure reason.
///
/// The `match` is exhaustive, so a new reason does not compile before it gets a word.
const fn reason_key(reason: LoadFailureReason) -> &'static str {
    match reason {
        LoadFailureReason::MachineNotReady => "link-reason-machine-not-ready",
        LoadFailureReason::InterlockRefused => "link-reason-interlock-refused",
        LoadFailureReason::PlcUnreachable => "link-reason-plc-unreachable",
        LoadFailureReason::WriteFailed => "link-reason-write-failed",
        LoadFailureReason::VerifyFailed => "link-reason-verify-failed",
        LoadFailureReason::DocumentChanged => "link-reason-document-changed",
        LoadFailureReason::AdapterRestarted => "link-reason-adapter-restarted",
        LoadFailureReason::HashMismatch => "link-reason-hash-mismatch",
        LoadFailureReason::Other => "link-reason-other",
    }
}

/// Return the key of the word of a `written` value.
const fn written_key(written: WrittenExtent) -> &'static str {
    match written {
        WrittenExtent::None => "link-written-none",
        WrittenExtent::Partial => "link-written-partial",
        WrittenExtent::All => "link-written-all",
        WrittenExtent::Unknown => "link-written-unknown",
    }
}

/// Build the failure line of a request that the stored state `Failed` ends.
///
/// The function solves one problem: the reason and the extent come from the stored outcome, which
/// the editor may set (`hash_mismatch`), and the vendor code comes from the received body, which
/// the stored outcome does not hold (ADR-0227 (cj)). A request in another state gets no line.
fn failure_of(t: Texts<'_>, request: &LinkRequest) -> Option<FailureView> {
    if request.request.state != EffectiveLoadRequestState::Failed {
        return None;
    }
    let row = &request.request.row;
    let Some(StoredOutcome::Failed { reason, written }) = row.outcome else {
        return None;
    };
    let vendor_code = match row.received {
        Some(LoadResultBody::Failed { vendor_code, .. }) => vendor_code,
        _other => None,
    };
    Some(FailureView {
        reason: t.get(reason_key(reason)),
        written: t.get(written_key(written)),
        vendor_code: vendor_code.map(|code| code.to_string()),
    })
}

/// Build the view of a load request from its effective state and its version.
fn request_badge(t: Texts<'_>, request: &LinkRequest) -> RequestView {
    RequestView {
        state: request_state_badge(t, request.request.state),
        reference: request.reference.to_string(),
        version: request.version_number.to_string(),
        failure: failure_of(t, request),
    }
}

/// Build the view of the loaded recipe of the last report.
fn loaded_view(t: Texts<'_>, recipe: &LoadedRecipe, comparison: LoadedComparison) -> LoadedView {
    LoadedView {
        reference: recipe.reference.to_string(),
        version: recipe.version.to_string(),
        comparison: loaded_badge(t, comparison),
    }
}
