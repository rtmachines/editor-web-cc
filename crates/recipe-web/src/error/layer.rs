//! The layer that turns a `WebError` into its answer (design D11, D13).

use std::sync::Arc;

use super::Retry;
use super::WebError;
use super::adapter_json::{ADAPTER_LANG, adapter_answer};
use super::answer::{ErrorContext, answer, logged, password_redirect};
use super::json::json_answer;
use crate::export_path::is_export_path;
use crate::i18n::Lang;
use crate::panic::PanicCaught;
use crate::pipeline::{HX_REQUEST, request_id_of};
use crate::routes::AccessTable;
use crate::state::WebState;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use recipe_domain::audit::RequestId;
use recipe_domain::error_codes::ErrorCode;

/// Take the error that an inner layer or a handler stored in `response`.
///
/// The marker of the inner panic layer becomes `WebError::Internal` with the request id
/// (ADR-0057 (a)). A response without an error or a marker gives `None`.
fn take_error(response: &mut Response, request_id: RequestId) -> Option<Arc<WebError>> {
    let extensions = response.extensions_mut();
    if extensions.remove::<PanicCaught>().is_some() {
        return Some(Arc::new(WebError::Internal { request_id }));
    }
    extensions.remove::<Arc<WebError>>()
}

/// Answer a failed passive request (ADR-0227, `api.md` section 5.3).
///
/// The function solves one problem: the poll of the status part must not replace the panel with an
/// error page. `204` has no body and no `HX-*` header, so HTMX swaps nothing and the panel keeps its
/// content and its render time. The error is logged once like every other error
/// (`reliability.md` section 1.1). `E-WEB-004` keeps the answer of the normal mapping with
/// `HX-Redirect: /login`, because a poll of an ended session must send the user to the login page.
/// `E-IDN-007` gets `204` with `HX-Redirect: /me/password`, because a poll of a session with
/// `must_change_password` must send the user to the password form (ADR-0228).
fn passive_answer(error: &WebError, ctx: &ErrorContext<'_>) -> Response {
    let code = error.code();
    if code == ErrorCode::WEB_004 {
        return answer(error, ctx);
    }
    logged(error, ctx);
    if code == ErrorCode::IDN_007 {
        return password_redirect();
    }
    StatusCode::NO_CONTENT.into_response()
}

/// Render the error of a handler.
///
/// A handler returns `Err(WebError)`. Its `IntoResponse` stores the error in the response
/// extensions, because only this layer knows the request id, the language, the HTMX header, and
/// the path. The layer reads them before the handler runs. Then it calls the JSON mapping on a
/// path of an export route (ADR-0053), the adapter mapping on a route of the class
/// `Access::Adapter` (ADR-0227), and the HTML mapping on every other route. A panic that
/// the inner panic layer caught gets the same answer as `WebError::Internal`.
///
/// A passive request, the poll of the link panel, is the one exception (`passive_answer`). It gets
/// `204`. `E-WEB-004` keeps its `401` with `HX-Redirect: /login`, and `E-IDN-007` gets `204` with
/// `HX-Redirect: /me/password` (ADR-0228).
pub(crate) async fn render_errors(
    State((state, routes)): State<(WebState, Arc<AccessTable>)>,
    request: Request,
    next: Next,
) -> Response {
    let adapter = routes.is_adapter(&request);
    let lang = if adapter {
        ADAPTER_LANG
    } else {
        Lang::from_headers(request.headers())
    };
    let htmx = request
        .headers()
        .get(HX_REQUEST)
        .is_some_and(|value| value == "true");
    let passive = routes.is_passive(&request);
    let export = is_export_path(request.uri().path());
    let request_id = request_id_of(&request);
    let mut response = next.run(request).await;
    let Some(error) = take_error(&mut response, request_id) else {
        return response;
    };
    let retry = response.extensions_mut().remove::<Retry>();
    let context = ErrorContext {
        request_id,
        lang,
        htmx,
        retry,
        state: &state,
    };
    if passive {
        passive_answer(&error, &context)
    } else if adapter {
        adapter_answer(&error, &context)
    } else if export {
        json_answer(&error, &context)
    } else {
        answer(&error, &context)
    }
}

#[cfg(test)]
mod passive_error_tests;
