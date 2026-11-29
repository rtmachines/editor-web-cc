//! `POST /recipes/{ref}/versions/{n}/load`: the load request of an approved version (`api.md`
//! section 2.5, ADR-0227 (ao), (ap), (bk), design D7 and D10).
//!
//! The route runs `RequestRecipeLoad`. A success answers with the element `#version-load`: the
//! fragment of the request and a fresh load form with a new `load_request_id`. A request without
//! HTMX gets `303` to the machine page. A known `load_request_id` gives the stored request, so a
//! second press of an old form names the state of the first request and stores nothing.

use axum::extract::rejection::{FormRejection, PathRejection};
use axum::extract::{Form, Path, State};
use axum::response::{IntoResponse, Response};
use recipe_app::machine_link::{RequestPolicy, RequestRecipeLoad, RequestRecipeLoadInput};
use recipe_app::ports::{LinkPolicy, LoadRequestRow};
use recipe_app::recipe::{GetRecipe, GetRecipeInput};
use recipe_domain::machine_link::{LoadRequestId, LoadRequestState};
use recipe_domain::plant::MachineCode;
use recipe_domain::recipe::ReferenceNumber;
use serde::Deserialize;

use super::load_form::{LoadForm, LoadPart, RequestedLoad};
use super::path_version;
use crate::error::{FieldReason, WebError};
use crate::pages::render::{render, see_other_path};
use crate::pages::request::PageRequest;
use crate::pages::saved_notice::saved_notice;
use crate::pages::texts::Texts;
use crate::state::WebState;

/// The name of the form field that holds the id of the new request.
const ID_FIELD: &str = "load_request_id";

/// The fields of the load form. An unknown field gives `422 E-WEB-008`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LoadFields {
    /// The id that the page gave to this form. It becomes the id of a new request.
    load_request_id: String,
    /// The session token. The CSRF layer checked it before the handler runs.
    #[serde(default, rename = "csrf_token")]
    _csrf_token: Option<String>,
}

impl LoadFields {
    /// Read the field `load_request_id`.
    ///
    /// # Errors
    ///
    /// Returns `E-WEB-008` for a text that is not a UUID. The page must load again.
    fn request_id(&self) -> Result<LoadRequestId, WebError> {
        LoadRequestId::parse(&self.load_request_id).map_err(|_reason| WebError::BadRequest {
            field: ID_FIELD,
            reason: FieldReason::Reload,
        })
    }
}

/// The answer `version-load.html`: the load part with a fresh form after a request.
///
/// The type solves one problem: the version page and the answer of the route render the same
/// element, so one template serves both.
#[derive(askama::Template)]
#[template(path = "version-load.html")]
struct LoadAnswer<'a> {
    t: Texts<'a>,
    load: LoadPart,
}

/// Return the look of the stored state `state`: the word key, the icon, and the badge class.
///
/// The function solves one problem: the answer names the state of the request with a word, an
/// icon, and a badge, never by color alone (`design-system.md` sections 9 and 10.15). The rows
/// follow the rows of the link panel. The route has no clock, so the state is the stored state.
const fn state_row(state: LoadRequestState) -> (&'static str, &'static str, &'static str) {
    const INFO: &str = "badge-diff-changed";
    const SUCCESS: &str = "badge-active";
    const ERROR: &str = "badge-diff-limit";
    const RETIRED: &str = "badge-retired";
    match state {
        LoadRequestState::Pending => ("load-state-pending", "alert-info", INFO),
        LoadRequestState::Claimed => ("load-state-claimed", "alert-info", INFO),
        LoadRequestState::Succeeded => ("load-state-succeeded", "alert-success", SUCCESS),
        LoadRequestState::Failed => ("load-state-failed", "alert-error", ERROR),
        LoadRequestState::Cancelled => ("load-state-cancelled", "user-inactive", RETIRED),
        LoadRequestState::Expired => ("load-state-expired", "user-inactive", RETIRED),
        LoadRequestState::Released => ("load-state-released", "user-inactive", RETIRED),
    }
}

/// Build the fragment of `row` for the machine `code`.
fn requested_load(
    t: Texts<'_>,
    row: &LoadRequestRow,
    (reference, number): (&ReferenceNumber, u32),
    code: MachineCode,
) -> RequestedLoad {
    let (key, icon, class) = state_row(row.state);
    RequestedLoad {
        class,
        icon,
        word: t.get(key),
        reference: reference.to_string(),
        version: number.to_string(),
        machine_href: format!("/machines/{code}"),
        machine_text: t.with_arg("version-load-machine-link", "machine", code),
    }
}

/// Read the code of the machine of the recipe, for the answer of a success.
///
/// The function solves one problem: the stored request holds only the id of its machine, and the
/// answer needs the code for the link and for the button of the fresh form. The read stands
/// before the command, so no read follows the commit. The read never replaces the answer of the
/// command: its error only leaves the answer without the code.
async fn machine_code_of(
    state: &WebState,
    request: &PageRequest,
    reference: &ReferenceNumber,
) -> Result<MachineCode, WebError> {
    let input = GetRecipeInput {
        reference: reference.clone(),
        page: 0,
    };
    let view = GetRecipe::new(state.identity().app().clone())
        .execute(request.auth()?.user(), &request.meta(), input)
        .await?;
    Ok(view.machine.code())
}

/// `POST /recipes/{ref}/versions/{n}/load`: ask the adapter to load the version into its machine.
///
/// The route answers `200` with `#version-load` for an HTMX request and `303` to the machine page
/// for a request without HTMX. When the read of the machine code failed before the command and the
/// command then committed, the route answers with the notice of ADR-0163.
///
/// # Errors
///
/// Returns `422 E-WEB-008` for a bad form. Returns the errors of `RequestRecipeLoad`, for example
/// `409 E-LNK-002`, `409 E-LNK-018`, and `503 E-WEB-009`.
pub(crate) async fn load(
    State(state): State<WebState>,
    path: Result<Path<(String, String)>, PathRejection>,
    request: PageRequest,
    form: Result<Form<LoadFields>, FormRejection>,
) -> Result<Response, WebError> {
    let (reference, number) = path_version(path)?;
    let Form(fields) = form?;
    let input = RequestRecipeLoadInput {
        reference: reference.clone(),
        number,
        request_id: fields.request_id()?,
    };
    let code = machine_code_of(&state, &request, &reference).await;
    let row = RequestRecipeLoad::new(
        state.identity().app().clone(),
        LinkPolicy::default(),
        RequestPolicy::default(),
    )
    .execute(request.auth()?.user(), &request.meta(), input)
    .await?;
    let t = Texts::new(state.bundles(), request.lang());
    let code = match code {
        Ok(code) => code,
        Err(fault) => {
            let href = format!("/machines/by-id/{}", row.machine);
            return saved_notice(
                request.is_htmx(),
                request.request_id(),
                t,
                &fault,
                &href,
                None,
            );
        }
    };
    if !request.is_htmx() {
        return see_other_path(&format!("/machines/{code}"), request.request_id(), []);
    }
    let target = (&reference, number);
    let mut form = LoadForm::fresh(t, &request, target, code)?;
    form.requested = Some(Box::new(requested_load(t, &row, target, code)));
    let answer = LoadAnswer {
        t,
        load: LoadPart::Form(form),
    };
    Ok(render(&answer, request.request_id())?.into_response())
}
