//! `POST /machines/{code}/load-requests/{request_id}/cancel` and `.../release` (`api.md` section
//! 2.2, ADR-0227, design D10).
//!
//! The routes run `CancelRecipeLoad` and `ReleaseRecipeLoad`. A success answers with a fresh
//! action part `#machine-link-actions`. A request without HTMX gets `303` to the machine page.
//! The answer comes from the result of the command and runs no read after the commit, so
//! ADR-0163 does not apply. The part holds the form of the active request that the result names,
//! which a repeated cancel or release can find as a newer request.

use axum::extract::rejection::{FormRejection, PathRejection};
use axum::extract::{Form, Path, State};
use axum::response::{IntoResponse, Response};
use recipe_app::error::{AppError, Missing};
use recipe_app::machine_link::LinkRequest;
use recipe_app::machine_link::{
    CancelRecipeLoad, CancelRecipeLoadInput, ReleaseRecipeLoad, ReleaseRecipeLoadInput,
};
use recipe_domain::machine_link::LoadRequestId;
use recipe_domain::plant::MachineCode;
use uuid::Uuid;

use super::link_actions::{ActionRights, LinkActions};
use crate::error::WebError;
use crate::pages::form_fields::TokenFields;
use crate::pages::path_values::machine_code;
use crate::pages::render::{render, see_other_path};
use crate::pages::request::PageRequest;
use crate::pages::texts::Texts;
use crate::state::WebState;

/// The answer `machine-link-actions.html`: the action part after a cancel or a release.
///
/// The type solves one problem: the machine page and the answers of the two routes render the
/// same element, so one template serves all of them.
#[derive(askama::Template)]
#[template(path = "machine-link-actions.html")]
struct ActionsAnswer<'a> {
    t: Texts<'a>,
    actions: LinkActions,
}

/// Read the path values `{code}` and `{request_id}`.
///
/// A malformed request id names no request, so it gives the same answer as an unknown request.
/// The error holds no text, so the typed value never reaches a message or a log line.
///
/// # Errors
///
/// Returns `404 E-WEB-005` for a bad code, a bad id, or a rejection of the path.
fn path_request(
    path: Result<Path<(String, String)>, PathRejection>,
) -> Result<(MachineCode, LoadRequestId), WebError> {
    let missing = |entity| WebError::App(AppError::NotFound { entity });
    let Path((code, id)) = path.map_err(|_rejection| missing(Missing::MalformedMachine))?;
    let request_id = LoadRequestId::parse(&id)
        .map_err(|_reason| missing(Missing::LoadRequest(LoadRequestId::from(Uuid::nil()))))?;
    Ok((machine_code(&code)?, request_id))
}

/// Answer a success: the fresh action part, or `303` to the machine page without HTMX.
fn ended(
    state: &WebState,
    request: &PageRequest,
    code: MachineCode,
    active: Option<&LinkRequest>,
) -> Result<Response, WebError> {
    if !request.is_htmx() {
        return see_other_path(&format!("/machines/{code}"), request.request_id(), []);
    }
    let t = Texts::new(state.bundles(), request.lang());
    let actions = LinkActions::new(
        t,
        code,
        request.csrf_token(),
        active,
        ActionRights::of(request)?,
    );
    let answer = ActionsAnswer { t, actions };
    Ok(render(&answer, request.request_id())?.into_response())
}

/// `POST /machines/{code}/load-requests/{request_id}/cancel`: cancel a `pending` load request.
///
/// # Errors
///
/// Returns `404 E-WEB-005` for a bad path value, an unknown request, or a request of another
/// machine. Returns `422 E-WEB-008` for a bad form. Returns the errors of `CancelRecipeLoad`, for
/// example `409 E-LNK-005` and `409 E-LNK-006`.
pub(super) async fn cancel(
    State(state): State<WebState>,
    path: Result<Path<(String, String)>, PathRejection>,
    request: PageRequest,
    form: Result<Form<TokenFields>, FormRejection>,
) -> Result<Response, WebError> {
    let (code, request_id) = path_request(path)?;
    let Form(_fields) = form?;
    let output = CancelRecipeLoad::new(state.identity().app().clone())
        .execute(
            request.auth()?.user(),
            &request.meta(),
            CancelRecipeLoadInput { code, request_id },
        )
        .await?;
    ended(&state, &request, code, output.active.as_ref())
}

/// `POST /machines/{code}/load-requests/{request_id}/release`: release a request that has no
/// result.
///
/// # Errors
///
/// Returns `404 E-WEB-005` for a bad path value, an unknown request, or a request of another
/// machine. Returns `422 E-WEB-008` for a bad form. Returns the errors of `ReleaseRecipeLoad`, for
/// example `409 E-LNK-017`.
pub(super) async fn release(
    State(state): State<WebState>,
    path: Result<Path<(String, String)>, PathRejection>,
    request: PageRequest,
    form: Result<Form<TokenFields>, FormRejection>,
) -> Result<Response, WebError> {
    let (code, request_id) = path_request(path)?;
    let Form(_fields) = form?;
    let output = ReleaseRecipeLoad::new(state.identity().app().clone())
        .execute(
            request.auth()?.user(),
            &request.meta(),
            ReleaseRecipeLoadInput { code, request_id },
        )
        .await?;
    ended(&state, &request, code, output.active.as_ref())
}
