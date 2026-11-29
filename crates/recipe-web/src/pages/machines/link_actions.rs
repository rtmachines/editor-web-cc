//! The action part of the link panel of the machine page (design D10, ADR-0227 (bl),
//! `design-system.md` section 10.15).
//!
//! The module solves one problem: the forms to cancel and to release a load request must stand
//! outside the polled status part, so that a poll never removes a form or its focus. The view model
//! here decides from the effective state of the active request which form the part holds, and it
//! holds only text, so the template needs no state rule and no permission check.

use fluent::FluentArgs;
use recipe_app::auth::Operation;
use recipe_app::machine_link::LinkRequest;
use recipe_domain::machine_link::EffectiveLoadRequestState;
use recipe_domain::plant::MachineCode;

use crate::error::WebError;
use crate::pages::request::PageRequest;
use crate::pages::texts::Texts;

/// What the person may do with the active request in the mode of the request.
///
/// The type solves one problem: the form of a command that the person may not run, or that the
/// mode blocks, must not stand on the page (ADR-0113). `PageRequest::may_run` answers both
/// questions, so the page asks it once for each command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ActionRights {
    /// True when `CancelRecipeLoad` may run.
    pub(crate) cancel: bool,
    /// True when `ReleaseRecipeLoad` may run.
    pub(crate) release: bool,
}

impl ActionRights {
    /// Read the rights of the person and the mode of `request`.
    ///
    /// # Errors
    ///
    /// Returns `E-WEB-004` when the request has no session.
    pub(crate) fn of(request: &PageRequest) -> Result<Self, WebError> {
        Ok(Self {
            cancel: request.may_run(Operation::CancelRecipeLoad)?,
            release: request.may_run(Operation::ReleaseRecipeLoad)?,
        })
    }
}

/// One form of the action part with its texts.
///
/// The type solves one problem: the cancel form and the release form differ only in their route
/// and their texts, so one view model feeds both blocks of the template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ActionForm {
    /// The route of the form, for example `/machines/M12/load-requests/<id>/cancel`.
    pub(super) action: String,
    /// The text of the `summary` of the disclosure.
    pub(super) summary: String,
    /// The text of the notice that the button names in `aria-describedby`.
    pub(super) notice: String,
    /// The text of the danger button, which names the reference number and the version number.
    pub(super) button: String,
}

/// The action part `#machine-link-actions` of one live machine.
///
/// The type solves one problem: the machine page and the answers of the cancel and release routes
/// show the same element, so one view model feeds one template. The part holds the cancel form, the
/// release form, or no form, and it stays on the page without a form because the answers of its
/// forms replace it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkActions {
    pub(super) csrf_token: String,
    pub(super) cancel: Option<ActionForm>,
    pub(super) release: Option<ActionForm>,
}

impl LinkActions {
    /// Build the action part of the machine `code` for its `active` request.
    ///
    /// The cancel form needs an effective `pending` request and `rights.cancel`. The release form
    /// needs an effective `unknown` request and `rights.release`. Any other state gives no form,
    /// so a part that a request outgrew holds no form of the old state.
    pub(crate) fn new(
        t: Texts<'_>,
        code: MachineCode,
        csrf_token: String,
        active: Option<&LinkRequest>,
        rights: ActionRights,
    ) -> Self {
        let form_of = |request: &LinkRequest, verb: &str, keys: [&str; 3]| {
            let [summary, notice, button] = keys;
            let mut args = FluentArgs::new();
            args.set("reference", request.reference.to_string());
            args.set("version", request.version_number.to_string());
            ActionForm {
                action: format!(
                    "/machines/{code}/load-requests/{}/{verb}",
                    request.request.row.id
                ),
                summary: t.get(summary),
                notice: t.get(notice),
                button: t.with(button, &args),
            }
        };
        let state = active.map(|request| (request, request.request.state));
        let cancel = state
            .filter(|(_, state)| *state == EffectiveLoadRequestState::Pending && rights.cancel)
            .map(|(request, _)| {
                form_of(
                    request,
                    "cancel",
                    [
                        "load-cancel-summary",
                        "load-cancel-notice",
                        "load-cancel-button",
                    ],
                )
            });
        let release = state
            .filter(|(_, state)| *state == EffectiveLoadRequestState::Unknown && rights.release)
            .map(|(request, _)| {
                form_of(
                    request,
                    "release",
                    [
                        "load-release-summary",
                        "load-release-instruction",
                        "load-release-button",
                    ],
                )
            });
        Self {
            csrf_token,
            cancel,
            release,
        }
    }

    /// Build the action part that holds no form, for the answer of a cancel or a release.
    ///
    /// The command result names no reference number and no version number, and no read follows
    /// the commit. So the answer shows no form, also when a newer request is active. The poll of
    /// the status part asks for a reload when that request is `unknown`.
    pub(crate) const fn without_forms(csrf_token: String) -> Self {
        Self {
            csrf_token,
            cancel: None,
            release: None,
        }
    }

    /// Tell whether the part holds the release form.
    pub(crate) const fn has_release_form(&self) -> bool {
        self.release.is_some()
    }
}

/// Tell whether the status part must ask the person to reload the page.
///
/// The function solves one problem: a request can become `unknown` while a page is open, and the
/// action part of that page then holds no release form. The poll replaces only the status part, so
/// the status part asks for a reload. It asks only when the mode permits the release, so never in
/// read-only mode (ADR-0227 (bl)). A page that holds the release form needs no hint.
pub(crate) fn needs_reload_hint(
    active: Option<&LinkRequest>,
    may_release: bool,
    has_release_form: bool,
) -> bool {
    let is_unknown =
        active.is_some_and(|request| request.request.state == EffectiveLoadRequestState::Unknown);
    is_unknown && may_release && !has_release_form
}
