//! The load part of the version page (`api.md` section 2.5, ADR-0227 (bj), (bk), design D10).
//!
//! The part solves one problem: the version page must offer a load only where the command can
//! succeed, and it must say why a `Utf8` machine gets none. The route `POST
//! /recipes/{ref}/versions/{n}/load` (module `load`) answers with the same part, with the
//! fragment of its request before a fresh form.

use recipe_app::auth::Operation;
use recipe_app::machine_link::new_load_request_id;
use recipe_app::recipe::VersionView;
use recipe_domain::export::{ExportStatus, v1_loadable_of};
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::{MachineCode, StringEncoding};
use recipe_domain::recipe::{ReferenceNumber, VersionState};

use crate::error::WebError;
use crate::pages::request::PageRequest;
use crate::pages::texts::Texts;

/// The load form of an `Approved` version of a live machine.
pub(crate) struct LoadForm {
    /// The address of the load route, for example `/recipes/R-100/versions/2/load`.
    pub(crate) action: String,
    /// The CSRF token of the session as hex text.
    pub(crate) csrf_token: String,
    /// The `load_request_id` of this render. The command stores it as the id of a new request.
    pub(crate) load_request_id: LoadRequestId,
    /// The text of the button, which names the machine code.
    pub(crate) button: String,
    /// The request that the route just stored or found, shown before the form. `None` on a page.
    pub(crate) requested: Option<Box<RequestedLoad>>,
}

/// The badge of a load request, the numbers of its version, and the link to the machine page.
///
/// The type solves one problem: the answer of the load route must name the state of the request
/// and link to the machine page (ADR-0227 (bk), `design-system.md` section 10.15). The type
/// holds only text, so the template needs no bundle lookup and no state rule.
pub(crate) struct RequestedLoad {
    /// The class of the badge of the state.
    pub(crate) class: &'static str,
    /// The name of the icon of the state.
    pub(crate) icon: &'static str,
    /// The word of the state in the language of the page.
    pub(crate) word: String,
    /// The reference number of the recipe.
    pub(crate) reference: String,
    /// The number of the version.
    pub(crate) version: String,
    /// The address of the machine page.
    pub(crate) machine_href: String,
    /// The text of the link to the machine page.
    pub(crate) machine_text: String,
}

impl LoadForm {
    /// Build the load form of version `number` of the recipe `reference` on the machine `code`.
    ///
    /// The form carries `load_request_id`, a new id, so one render stands for one request
    /// (ADR-0227 (bk)). The caller makes the id, so a failed read of random bytes stops the caller
    /// before it commits anything.
    ///
    /// # Errors
    ///
    /// Returns `E-WEB-004` when the request has no session.
    pub(crate) fn fresh(
        t: Texts<'_>,
        request: &PageRequest,
        (reference, number): (&ReferenceNumber, u32),
        code: MachineCode,
        load_request_id: LoadRequestId,
    ) -> Result<Self, WebError> {
        Ok(Self {
            action: format!("/recipes/{reference}/versions/{number}/load"),
            csrf_token: request.csrf_token(),
            load_request_id,
            button: t.with_arg("version-load-button", "machine", code),
            requested: None,
        })
    }
}

/// What stands in the element `#version-load`.
///
/// The type solves one problem: a loadable version gets the form, and a `Utf8` machine gets a
/// notice in the same place (decision 12). The two never stand together.
pub(crate) enum LoadPart {
    /// The load form.
    Form(LoadForm),
    /// The notice that the machine has the string encoding `Utf8` and gets no load.
    Utf8Notice(String),
}

/// Build the load part of `view`, or `None` when the page shows neither the form nor the notice.
///
/// The function solves one problem: the page must not offer a load that the command refuses. The
/// part needs an `Approved` version of a live recipe on a live machine, and a role that may run
/// `RequestRecipeLoad` in the mode of the request. A `Utf8` machine gets the notice. Any other
/// machine gets the form only when the document v1 of the version has `loadable = true`
/// (ADR-0202 (l)). The `rule_codes` of the view are not empty exactly when a stored part breaks a
/// current rule, so the check needs no new read.
///
/// # Errors
///
/// Returns `E-WEB-004` when the request has no session. Returns `E-WEB-011` when the system gives
/// no random bytes for the `load_request_id`.
pub(crate) fn load_part(
    t: Texts<'_>,
    request: &PageRequest,
    view: &VersionView,
) -> Result<Option<LoadPart>, WebError> {
    let machine = &view.machine;
    let offered = view.detail.state == VersionState::Approved
        && !view.recipe.is_deleted()
        && machine.is_live()
        && request.may_run(Operation::RequestRecipeLoad)?;
    if !offered {
        return Ok(None);
    }
    let encoding = machine.string_encoding();
    if encoding == StringEncoding::Utf8 {
        return Ok(Some(LoadPart::Utf8Notice(t.get("load-utf8-unavailable"))));
    }
    let has_rule_fault = !view.rule_codes.is_empty();
    if !v1_loadable_of(ExportStatus::Approved, has_rule_fault, encoding) {
        return Ok(None);
    }
    let form = LoadForm::fresh(
        t,
        request,
        (view.recipe.reference(), view.detail.number),
        machine.code(),
        new_load_request_id()?,
    )?;
    Ok(Some(LoadPart::Form(form)))
}
