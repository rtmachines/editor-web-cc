//! Tests of the badge classes of the link panel (`design-system.md` section 9).
//!
//! Each state of the machine link has a class that names the state. A class of another feature
//! never stands for a link state.

use recipe_app::machine_link::LoadedComparison;
use recipe_domain::machine_link::{EffectiveLinkState, EffectiveLoadRequestState, MachineState};

use super::link_panel::{StateBadge, link_state_badge, loaded_badge, request_state_badge};
use crate::i18n::{Bundles, Lang};
use crate::pages::texts::Texts;

/// The classes of other features that the link panel must not use.
const FOREIGN_CLASSES: [&str; 5] = [
    "badge-active",
    "badge-retired",
    "badge-outdated",
    "badge-diff-limit",
    "badge-diff-changed",
];

fn texts(bundles: &Bundles) -> Texts<'_> {
    Texts::new(bundles, Lang::En)
}

fn assert_own_class(badge: &StateBadge, expected: &str) {
    assert_eq!(badge.class, expected);
    assert!(!FOREIGN_CLASSES.contains(&badge.class), "{}", badge.class);
}

#[test]
fn link_panel_badges_each_load_request_state_has_a_class_that_names_the_state() {
    let bundles = Bundles::load().unwrap();
    let rows = [
        (
            EffectiveLoadRequestState::Pending,
            "badge-load-state-pending",
        ),
        (
            EffectiveLoadRequestState::Claimed,
            "badge-load-state-claimed",
        ),
        (
            EffectiveLoadRequestState::Unknown,
            "badge-load-state-unknown",
        ),
        (
            EffectiveLoadRequestState::Succeeded,
            "badge-load-state-succeeded",
        ),
        (EffectiveLoadRequestState::Failed, "badge-load-state-failed"),
        (
            EffectiveLoadRequestState::Cancelled,
            "badge-load-state-cancelled",
        ),
        (
            EffectiveLoadRequestState::Expired,
            "badge-load-state-expired",
        ),
        (
            EffectiveLoadRequestState::Released,
            "badge-load-state-released",
        ),
    ];
    for (state, class) in rows {
        assert_own_class(&request_state_badge(texts(&bundles), state), class);
    }
}

#[test]
fn link_panel_badges_each_link_state_has_a_class_that_names_the_state() {
    let bundles = Bundles::load().unwrap();
    let rows = [
        (EffectiveLinkState::NoLink, "badge-link-state-no-link"),
        (
            EffectiveLinkState::Reported(MachineState::ReadyForChangeover),
            "badge-link-state-ready-for-changeover",
        ),
        (
            EffectiveLinkState::Reported(MachineState::Running),
            "badge-link-state-running",
        ),
        (
            EffectiveLinkState::Reported(MachineState::Stopped),
            "badge-link-state-stopped",
        ),
        (
            EffectiveLinkState::Reported(MachineState::Fault),
            "badge-link-state-fault",
        ),
    ];
    for (state, class) in rows {
        let badge = link_state_badge(texts(&bundles), state);
        assert_own_class(&badge, class);
    }
}

#[test]
fn link_panel_badges_each_loaded_comparison_has_a_class_that_names_the_comparison() {
    let bundles = Bundles::load().unwrap();
    let rows = [
        (
            LoadedComparison::ApprovedVersion,
            "badge-link-loaded-approved",
        ),
        (LoadedComparison::OtherVersion, "badge-link-loaded-other"),
        (LoadedComparison::UnknownRecipe, "badge-link-loaded-unknown"),
    ];
    for (comparison, class) in rows {
        let badge = loaded_badge(texts(&bundles), comparison);
        assert_own_class(&badge, class);
    }
}
