//! The matrix rows and the sweep pages of the machine pages (design D12).
//!
//! `routes::tests` and `pages::sweep_tests` collect both lists. The rows of task 7.1 and later
//! tasks are added in the order of the tasks.

use axum::http::{Method, StatusCode};

use crate::routes::matrix::{Endpoint, Want, endpoint};
use crate::test_support::plant::M12_ID;

/// Return the matrix rows of the machine routes.
///
/// A row holds an endpoint and the answer for each of the six principals: no session, the
/// Administrator, the ProcessEngineer, the Operator, the user who must change the password, and the
/// deactivated user (`api.md` section 3.3).
pub(crate) fn route_rows() -> Vec<(Endpoint, [Want; 6])> {
    use Want::{Conflict, Forbidden, Login, Page, Password, Redirect, Status};
    // The machine M7 has a live draft, so its archive gives E-PLT-011 (a test of the module
    // `commands_tests` covers the success on a machine without a draft).
    let blocked = Conflict("E-PLT-011");
    let renamed = Redirect("/machines/M7");
    let view = [Login, Page, Page, Page, Password, Login];
    let manage = [Login, Page, Page, Forbidden, Password, Login];
    let created = Redirect("/machines/M99");
    let connected = Redirect("/machines/M7");
    // The machine M7 is an S7 machine with a version, so the encoding Latin1 passes the platform
    // check and then gives E-PLT-054 (the tests of `machine_string_encoding_tests` cover success).
    let frozen = Conflict("E-PLT-054");
    // The matrix store holds no load request, so each role with the permission gets `404`.
    let absent = Status(StatusCode::NOT_FOUND, "E-WEB-005");
    let load = [Login, absent, absent, absent, Password, Login];
    vec![
        (endpoint(Method::GET, "/machines", ""), view),
        (endpoint(Method::GET, "/machines/new", ""), manage),
        (
            endpoint(
                Method::POST,
                "/machines",
                "code=M99&name=Created&plc_platform=S7_300&string_encoding=Latin1&db_number=1&main_unit_name=Infeed",
            ),
            [Login, created, created, Forbidden, Password, Login],
        ),
        (endpoint(Method::GET, "/machines/{code}", ""), view),
        (endpoint(Method::GET, "/machines/by-id/{uuid}", ""), view),
        (endpoint(Method::GET, "/machines/{code}/units", ""), view),
        (
            endpoint(Method::GET, "/machines/{code}/connection/edit", ""),
            manage,
        ),
        (
            endpoint(
                Method::POST,
                "/machines/{code}/rename",
                "name=Renamed&machine_id=73570001-0000-0000-0000-000000000007",
            ),
            [Login, renamed, renamed, Forbidden, Password, Login],
        ),
        (
            endpoint(
                Method::POST,
                "/machines/{code}/archive",
                "machine_id=73570001-0000-0000-0000-000000000007",
            ),
            [Login, blocked, blocked, Forbidden, Password, Login],
        ),
        (
            endpoint(
                Method::POST,
                "/machines/{code}/data-block",
                "db_number=2&machine_id=73570001-0000-0000-0000-000000000007",
            ),
            [Login, connected, connected, Forbidden, Password, Login],
        ),
        (
            endpoint(
                Method::POST,
                "/machines/{code}/string-encoding",
                "string_encoding=Latin1&machine_id=73570001-0000-0000-0000-000000000007",
            ),
            [Login, frozen, frozen, Forbidden, Password, Login],
        ),
        (
            endpoint(
                Method::POST,
                "/machines/{code}/connection",
                "row_version=0&host=10.0.0.5&rack=0&slot=2&machine_id=73570001-0000-0000-0000-000000000007",
            ),
            [Login, connected, connected, Forbidden, Password, Login],
        ),
        (
            endpoint(
                Method::POST,
                "/machines/{code}/load-requests/{request_id}/cancel",
                "",
            ),
            load,
        ),
        (
            endpoint(
                Method::POST,
                "/machines/{code}/load-requests/{request_id}/release",
                "",
            ),
            load,
        ),
    ]
}

/// Return the pattern and the request path of each full `GET` page of the machine pages.
///
/// The sweep requests each page in both languages.
pub(crate) fn sweep_pages() -> Vec<(&'static str, String)> {
    vec![
        ("/machines", "/machines".to_owned()),
        ("/machines/new", "/machines/new".to_owned()),
        ("/machines/{code}", "/machines/M7".to_owned()),
        (
            "/machines/by-id/{uuid}",
            format!("/machines/by-id/{M12_ID}"),
        ),
        ("/machines/{code}/units", "/machines/M7/units".to_owned()),
        (
            "/machines/{code}/connection/edit",
            "/machines/M7/connection/edit".to_owned(),
        ),
    ]
}
