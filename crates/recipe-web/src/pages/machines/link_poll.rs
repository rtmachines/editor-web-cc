//! The answer to the poll of the status part of the link panel (design D10, `api.md` sections 7.2
//! and 9, ADR-0227 (bf)).
//!
//! The module solves one problem: the poll of an open machine page must show the state of the same
//! machine or end. The poll sends the identifier that the page showed. A machine that the page no
//! longer shows gets the terminal status part, so the swap ends the polling and no state of another
//! machine reaches the page. The code of an archived machine can belong to a new machine (A32).

use askama::Template;
use axum::extract::Query;
use axum::extract::rejection::QueryRejection;
use axum::response::{IntoResponse, Response};
use recipe_app::error::AppError;
use recipe_app::plant::{GetMachine, GetMachineInput, MachineRef};
use recipe_domain::plant::MachineId;

use super::link_panel::LinkPanel;
use super::page::link_panel;
use crate::error::WebError;
use crate::pages::path_values::machine_id;
use crate::pages::render::render;
use crate::pages::request::PageRequest;
use crate::pages::texts::Texts;
use crate::state::WebState;

/// The `HX-Target` of the poll: the `id` of the status part (`api.md` section 7.2).
const POLL_TARGET: &str = "machine-link-panel";

/// The status part of one live machine as the answer to a poll.
///
/// The type solves one problem: the poll replaces the status part and nothing else, so the answer
/// is the element of the machine page without the layout.
#[derive(Template)]
#[template(path = "machine-link-panel.html")]
struct StatusPart<'a> {
    t: Texts<'a>,
    panel: LinkPanel,
}

/// The terminal status part: the notice that the machine changed.
///
/// The type solves one problem: a poll for a machine that changed must end the polling. The
/// template has no `hx-get` and no `hx-trigger`, so the swap removes both.
#[derive(Template)]
#[template(path = "machine-link-changed.html")]
struct TerminalPart {
    text: String,
}

/// Tell whether `request` is a poll of the status part: `HX-Request: true` and
/// `HX-Target: machine-link-panel` (`api.md` section 7.2).
///
/// The caller is a handler of `GET /machines/{code}` or `GET /machines/by-id/{uuid}`, so the
/// method and the route are known.
pub(super) fn is_poll(request: &PageRequest) -> bool {
    request.is_htmx() && request.hx_target() == Some(POLL_TARGET)
}

/// The pairs of the query string, in the order of the request.
///
/// The type solves one problem: the poll adds `machine_id` to the query of the page, and a
/// request that is not a poll must still treat that key as an unknown key. A list of pairs lets
/// the poll read the key without a field in `CodeQuery`.
pub(super) type QueryPairs = Result<Query<Vec<(String, String)>>, QueryRejection>;

/// Read the machine that the page showed from the query key `machine_id`.
///
/// A missing, repeated, or malformed value gives `None`, and `None` names no machine. A query that
/// cannot be read gives `None` too.
pub(super) fn shown_machine(pairs: QueryPairs) -> Option<MachineId> {
    let Query(pairs) = pairs.ok()?;
    let mut values = pairs
        .iter()
        .filter(|(key, _)| key == "machine_id")
        .map(|(_, value)| value);
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    machine_id(value).ok()
}

/// Answer a poll for the machine that `reference` names.
///
/// The answer is the status part when a live machine with the identifier `shown` exists. In every
/// other case it is the terminal status part: an archived machine, a missing machine, and a
/// missing, malformed, or other `shown`.
///
/// # Errors
///
/// Returns the error of `GetMachine` or `GetMachineLink`, for example `E-WEB-002` for a role
/// without `RecipeView`. `NotFound` is not an error here, because it gives the terminal part.
pub(super) async fn answer(
    state: &WebState,
    request: &PageRequest,
    reference: MachineRef,
    shown: Option<MachineId>,
) -> Result<Response, WebError> {
    let t = Texts::new(state.bundles(), request.lang());
    let found = GetMachine::new(state.identity().app().clone())
        .execute(
            request.auth()?.user(),
            &request.meta(),
            GetMachineInput {
                machine: reference,
                archived: None,
            },
        )
        .await;
    let machine = match found {
        Ok(view) => Some(view.machine),
        Err(AppError::NotFound { .. }) => None,
        Err(other) => return Err(other.into()),
    };
    let live = machine.filter(|machine| machine.is_live() && Some(machine.id()) == shown);
    let panel = match live {
        Some(machine) => link_panel(state, request, t, &machine).await?,
        None => None,
    };
    match panel {
        Some(panel) => Ok(render(&StatusPart { t, panel }, request.request_id())?.into_response()),
        None => {
            let part = TerminalPart {
                text: t.get("link-panel-machine-changed"),
            };
            Ok(render(&part, request.request_id())?.into_response())
        }
    }
}
