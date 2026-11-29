//! The JSON answer of an error on an adapter route (ADR-0227, `api.md` section 10.2).

use axum::http::HeaderValue;
use axum::http::StatusCode;
use axum::http::header::{CONTENT_TYPE, RETRY_AFTER, WWW_AUTHENTICATE};
use axum::response::{IntoResponse, Response};
use recipe_app::error::AppError;
use recipe_domain::error_codes::ErrorCode;
use recipe_domain::machine_link::LinkError;
use recipe_export::error_body;
use serde::Serialize;

use super::WebError;
use super::answer::{ErrorContext, args_of, logged, retry_after_of, sentence_of};
use crate::i18n::Lang;

/// The language of every adapter answer. An adapter route reads no cookie (`api.md` section 10.2).
pub(super) const ADAPTER_LANG: Lang = Lang::Pl;
/// The media type of the JSON error body.
const JSON: &str = "application/json";
/// The challenge of a `401` answer (ADR-0227).
///
/// The scheme `RecipeAdapter` is unknown to a browser, so the browser shows no password dialog.
/// The value never has the scheme `Basic`.
const CHALLENGE: &str = "RecipeAdapter realm=\"adapter\"";

/// The JSON error body of an adapter route.
///
/// The type solves one problem: only `E-LNK-009` adds the field `path`, and the fields keep the
/// order of `api.md` section 10.2. A field with `None` is not in the body.
#[derive(Serialize)]
struct AdapterErrorBody<'a> {
    /// The error code, for example `E-LNK-009`.
    code: &'a str,
    /// The sentence of the code in the language `pl`.
    message: &'a str,
    /// The id of the request.
    request_id: String,
    /// The place of the fault in the request body. Only `E-LNK-009` has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<&'a str>,
}

/// Return the path of the fault that `E-LNK-009` carries.
fn path_of(error: &WebError) -> Option<&str> {
    match error {
        WebError::App(AppError::Link(LinkError::BadBody { path })) => Some(path.as_str()),
        _other => None,
    }
}

/// Write the body. A failed serialization gives the body of the export routes without a path.
fn body_of(shown: ErrorCode, message: &str, error: &WebError, ctx: &ErrorContext<'_>) -> Vec<u8> {
    let body = AdapterErrorBody {
        code: shown.as_str(),
        message,
        request_id: ctx.request_id.to_string(),
        path: path_of(error),
    };
    serde_json::to_vec(&body).unwrap_or_else(|_failure| error_body(shown, message, ctx.request_id))
}

/// Map an error on an adapter route to its answer and write its one log line.
///
/// The body is the JSON object of `api.md` section 10.2. The status is the status of the HTML
/// answer. `message` is the sentence of the code in the language `pl`. The answer never redirects
/// and has no `HX-*` header and no cookie. `Retry-After` stays on `503` and `429`. A `401` answer
/// carries `WWW-Authenticate: RecipeAdapter realm="adapter"`.
pub(crate) fn adapter_answer(error: &WebError, ctx: &ErrorContext<'_>) -> Response {
    let (shown, status) = logged(error, ctx);
    let message = sentence_of(error, shown, &args_of(error, ctx), ctx);
    let body = body_of(shown, &message, error, ctx);
    let mut response = (
        status,
        [(CONTENT_TYPE, HeaderValue::from_static(JSON))],
        body,
    )
        .into_response();
    if let Some(seconds) = retry_after_of(error, status, ctx) {
        response
            .headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from(seconds));
    }
    if status == StatusCode::UNAUTHORIZED {
        response
            .headers_mut()
            .insert(WWW_AUTHENTICATE, HeaderValue::from_static(CHALLENGE));
    }
    response
}
