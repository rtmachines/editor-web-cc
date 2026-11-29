//! The session layer (design D10, D11 step 7, `api.md` section 7.1).

use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::Response;
use recipe_app::auth::{Operation, Requirement};
use recipe_app::error::AppError;
use recipe_app::identity::{Authenticated, authenticate, authenticate_passive};
use recipe_domain::identity::SessionToken;
use tracing::Span;

use crate::cookies::{request_cookie, session_cookie_name};
use crate::error::WebError;
use crate::pipeline::HX_REQUEST;
use crate::routes::Access;
use crate::state::WebState;

/// The header that names the element which receives the answer.
const HX_TARGET: &str = "hx-target";
/// The `id` of the status part of the link panel. Its poll sets it as `HX-Target`.
const PASSIVE_TARGET: &str = "machine-link-panel";

/// What a route needs from the session cookie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SessionNeed {
    /// The route ignores the cookie. It sees no session.
    Ignore,
    /// The route uses a valid session and works without one.
    Optional,
    /// The route needs a valid session. Else the answer is `E-WEB-004`.
    Required,
}

impl Access {
    /// Return what the route needs from the session cookie.
    fn session_need(self) -> SessionNeed {
        match self {
            Self::Authenticated => SessionNeed::Required,
            Self::Static | Self::Basic(_) | Self::Adapter(_) => SessionNeed::Ignore,
            Self::Lang => SessionNeed::Optional,
            Self::Operation(operation) => match operation.requirement() {
                Requirement::NoSession => SessionNeed::Ignore,
                Requirement::Permission(_)
                | Requirement::AnyOf(..)
                | Requirement::Authenticated => SessionNeed::Required,
            },
        }
    }
}

/// Tell whether a request is a passive request (design D10, `api.md` section 7.2).
///
/// The function solves one problem: the poll of the link panel must not keep a session alive. A
/// request is passive only when it is a `GET` of a machine page with both headers
/// `HX-Request: true` and `HX-Target: machine-link-panel`. Any other method, route, or header
/// set is a normal request that renews the session.
pub(crate) fn is_passive(access: Access, request: &Request) -> bool {
    let headers = request.headers();
    let has_header = |name: &str, expected: &str| {
        headers
            .get(name)
            .is_some_and(|value| value.as_bytes() == expected.as_bytes())
    };
    request.method() == Method::GET
        && matches!(access, Access::Operation(Operation::GetMachine))
        && has_header(HX_REQUEST, "true")
        && has_header(HX_TARGET, PASSIVE_TARGET)
}

/// Add the span fields of a session to the span of the request.
fn record_session(session: &Authenticated) {
    let span = Span::current();
    span.record(
        "session_ref",
        tracing::field::display(session.session_ref()),
    );
    span.record("user_id", tracing::field::display(session.user().user()));
    span.record("role", tracing::field::display(session.user().role()));
}

/// Turn the session cookie into `Option<Authenticated>` and store it as a request extension.
///
/// A missing or invalid cookie gives `None`. A route that needs a session answers `E-WEB-004`
/// for `None`. A route with the requirement `NoSession` ignores the cookie. A request that
/// matched no route goes on, because the fallback serves no data.
///
/// A passive request checks the session without a renewal (`is_passive`, ADR-0227).
pub(crate) async fn session_layer(
    State(state): State<WebState>,
    mut request: Request,
    next: Next,
) -> Result<Response, WebError> {
    let Some(access) = request.extensions().get::<Access>().copied() else {
        return Ok(next.run(request).await);
    };
    let need = access.session_need();
    let passive = is_passive(access, &request);
    let session = if need == SessionNeed::Ignore {
        None
    } else {
        let token = request_cookie(
            request.headers(),
            session_cookie_name(state.settings().secure),
        )
        .and_then(|text| SessionToken::parse(&text).ok());
        match token {
            Some(token) if passive => authenticate_passive(state.identity(), &token).await?,
            Some(token) => authenticate(state.identity(), &token).await?,
            None => None,
        }
    };
    if need == SessionNeed::Required && session.is_none() {
        return Err(WebError::App(AppError::Unauthenticated));
    }
    if let Some(session) = &session {
        record_session(session);
    }
    request.extensions_mut().insert(session);
    Ok(next.run(request).await)
}

#[cfg(test)]
mod passive_request_tests;
