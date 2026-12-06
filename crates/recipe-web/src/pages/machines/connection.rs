//! `GET /machines/{code}/connection/edit`: the form of the PLC connection of a machine
//! (`api.md` section 2.2, ADR-0154, design D8).
//!
//! The platform of the machine decides the fields of the form and the list of modes (ADR-0230).
//! An S7 platform shows the fields of both of its modes, and the server refuses a field of the
//! other mode with `E-PLT-028`. The password input never has a `value`, because the query
//! `GetPlcConnectionForm` holds no password (R31, A47).

use askama::Template;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use recipe_app::auth::Operation;
use recipe_app::error::AppError;
use recipe_app::plant::{
    GetPlcConnectionForm, PlcConnectionForm, PlcConnectionFormInput, SetPlcConnectionOutput,
};
use recipe_app::ports::NonEmpty;
use recipe_domain::plant::{CommMode, MachineCode, MachineId, PlantError, PlcConnection};
use serde::Deserialize;

use crate::error::{FieldError, FormErrors, WebError};
use crate::layout::{Layout, NavTarget};
use crate::pages::draft_reply::refused;
use crate::pages::form_fields::{form_machine, machine_query, settle_form_query};
use crate::pages::path_values::{path_code, query_values};
use crate::pages::render::render;
use crate::pages::request::PageRequest;
use crate::pages::texts::Texts;
use crate::state::WebState;

/// Return the key of the text of a communication mode in the bundles.
pub(super) const fn mode_key(mode: CommMode) -> &'static str {
    match mode {
        CommMode::S7Comm => "connection-mode-s7comm",
        CommMode::RestApi => "connection-mode-restapi",
        CommMode::Ads => "connection-mode-ads",
        CommMode::OpcUa => "connection-mode-opcua",
        CommMode::CodesysV3 => "connection-mode-codesysv3",
        CommMode::ModbusTcp => "connection-mode-modbustcp",
    }
}

/// One option of the list of communication modes.
struct ModeOption {
    value: &'static str,
    text: String,
}

/// The data of the connection form: the shape of the platform, the stored values, and the texts.
///
/// The type solves one problem: one template shows the S7 shape and the IEC shape. It has no
/// field for a password, so the template cannot show one.
struct ConnectionFormView {
    action: String,
    csrf_token: String,
    /// The id of the machine that the form belongs to. The hidden field `machine_id` holds it.
    machine_id: String,
    row_version: i64,
    is_s7: bool,
    host: String,
    rack: String,
    slot: String,
    port: String,
    address: String,
    modes: Vec<ModeOption>,
    mode: String,
    /// The hint of the mode list. On an S7 platform it names the fields of each mode.
    mode_hint: String,
    login: String,
    /// The hint of the password input. It tells whether the record holds a password.
    password_hint: String,
    /// True when the refused request held a password. The form then asks to type it again.
    password_reenter: bool,
    /// True when read-only mode blocks the form, so the notice stands in its place (ADR-0113 (d)).
    blocked: bool,
    /// True when the answer swaps the form out of band (ADR-0041 (e)).
    oob: bool,
    /// The error lines under the inputs. A form without errors has none.
    errors: FormErrors,
}

/// The texts of the inputs of the form: the stored record, or the texts that a refused request
/// sent. A machine without a record gives empty texts. The type has no password.
#[derive(Default)]
pub(super) struct InputTexts {
    pub(super) host: String,
    pub(super) rack: String,
    pub(super) slot: String,
    pub(super) port: String,
    pub(super) address: String,
    pub(super) mode: String,
    pub(super) login: String,
}

impl InputTexts {
    /// Return the texts without the address (owner decision 16, ADR-0230 (k)).
    ///
    /// An address that the grammar of `RestApi` refuses can hold a secret, for example userinfo.
    /// The refused form therefore never shows it. This is the one exception to ADR-0041 (e).
    pub(super) fn without_address(self) -> Self {
        Self {
            address: String::new(),
            ..self
        }
    }

    /// Turn the stored record into the texts of the inputs.
    fn of(connection: Option<&PlcConnection>) -> Self {
        match connection {
            None => Self::default(),
            Some(PlcConnection::S7Comm { host, rack, slot }) => Self {
                host: host.to_string(),
                rack: rack.value().to_string(),
                slot: slot.value().to_string(),
                mode: CommMode::S7Comm.as_str().to_owned(),
                ..Self::default()
            },
            Some(PlcConnection::Endpoint {
                host,
                port,
                address,
                mode,
                login,
            }) => Self {
                host: host.to_string(),
                port: port.value().to_string(),
                address: address.to_string(),
                mode: mode.as_str().to_owned(),
                login: login.as_ref().map(ToString::to_string).unwrap_or_default(),
                ..Self::default()
            },
        }
    }
}

impl ConnectionFormView {
    /// Build the form from the answer of the query.
    fn new(t: Texts<'_>, form: &PlcConnectionForm, csrf_token: String, blocked: bool) -> Self {
        let stored = InputTexts::of(form.connection.as_ref());
        // An IEC form starts with the empty prompt, so the user chooses the mode on a first save.
        // An S7 form has no prompt, because an empty mode means `S7Comm` (D1 of `plc-comm-driver`).
        let prompt = (!form.platform.is_s7()).then(|| ModeOption {
            value: "",
            text: t.get("connection-mode-choose"),
        });
        let modes = prompt
            .into_iter()
            .chain(
                CommMode::permitted_on(form.platform)
                    .iter()
                    .map(|mode| ModeOption {
                        value: mode.as_str(),
                        text: t.get(mode_key(*mode)),
                    }),
            )
            .collect();
        let mode = match stored.mode {
            empty if empty.is_empty() && form.platform.is_s7() => {
                CommMode::S7Comm.as_str().to_owned()
            }
            stored_mode => stored_mode,
        };
        let password_key = if form.password_set {
            "connection-password-stored"
        } else {
            "connection-password-none"
        };
        Self {
            action: format!("/machines/{}/connection", form.code),
            csrf_token,
            machine_id: form.machine.to_string(),
            row_version: form.row_version,
            is_s7: form.platform.is_s7(),
            host: stored.host,
            rack: stored.rack,
            slot: stored.slot,
            port: stored.port,
            address: stored.address,
            modes,
            mode,
            mode_hint: t.get(if form.platform.is_s7() {
                "connection-mode-s7-hint"
            } else {
                "connection-mode-hint"
            }),
            login: stored.login,
            password_hint: t.get(password_key),
            password_reenter: false,
            blocked,
            oob: false,
            errors: FormErrors::default(),
        }
    }

    /// Return the form of a refused request: the sent texts, the sent `row_version`, and the
    /// error lines, swapped out of band (ADR-0041 (e)). The password input stays empty. The flag
    /// `password_reenter` is true when the request held a password, so the form shows the hint
    /// that asks to type it again (design D8). The form never holds the password itself.
    fn sent(
        self,
        texts: InputTexts,
        row_version: i64,
        password_reenter: bool,
        errors: FormErrors,
    ) -> Self {
        Self {
            host: texts.host,
            rack: texts.rack,
            slot: texts.slot,
            port: texts.port,
            address: texts.address,
            mode: texts.mode,
            login: texts.login,
            row_version,
            password_reenter,
            oob: true,
            errors,
            ..self
        }
    }

    /// Build the form of a saved request from the output of the command: the saved record, the new
    /// `row_version`, and no error line, swapped out of band (ADR-0041 (h)). The password input
    /// stays empty.
    fn saved(t: Texts<'_>, output: &SetPlcConnectionOutput, csrf_token: String) -> Self {
        Self {
            oob: true,
            ..Self::new(t, &output.form, csrf_token, false)
        }
    }
}

/// The inputs of the S7 shape of the form, by their `id`. The shape holds the fields of both modes.
const S7_INPUTS: [&str; 8] = [
    "host",
    "rack",
    "slot",
    "port",
    "address",
    "comm_mode",
    "login",
    "password",
];
/// The inputs of the IEC shape of the form, by their `id`.
const IEC_INPUTS: [&str; 6] = ["host", "port", "address", "comm_mode", "login", "password"];

/// Return true when the form of the platform shape has an input with the `id` `field`.
///
/// A line of an input that the form lacks has no target, so the summary shows it without a link.
pub(super) fn shows_input(is_s7: bool, field: &str) -> bool {
    let inputs: &[&str] = if is_s7 { &S7_INPUTS } else { &IEC_INPUTS };
    inputs.contains(&field)
}

/// The page `machine-connection.html`.
#[derive(Template)]
#[template(path = "machine-connection.html")]
struct ConnectionPage<'a> {
    layout: Layout<'a>,
    t: Texts<'a>,
    machine_href: String,
    machine_link: String,
    form: ConnectionFormView,
}

/// The block `form` of `machine-connection.html` alone: the form that an error answer swaps out of
/// band.
#[derive(Template)]
#[template(path = "machine-connection.html", block = "form")]
struct ConnectionFormBlock<'a> {
    t: Texts<'a>,
    form: ConnectionFormView,
}

/// Run `GetPlcConnectionForm`. The query checks `MachineManage` first (ADR-0046 (a)).
pub(super) async fn connection_form(
    state: &WebState,
    request: &PageRequest,
    code: MachineCode,
) -> Result<PlcConnectionForm, WebError> {
    Ok(GetPlcConnectionForm::new(state.identity().app().clone())
        .execute(
            request.auth()?.user(),
            &request.meta(),
            PlcConnectionFormInput { code },
        )
        .await?)
}

/// Build the error of a refused save: every line and the form with the sent texts (ADR-0041 (e)).
///
/// `lines` builds the lines from the shape of the platform, because a line of an input that the
/// form lacks has no link. The error of `GetPlcConnectionForm` wins, for example `404 E-WEB-005`.
/// The sent `row_version` stays in the form, so the next save compares the token that the page
/// showed. The flag `password_reenter` tells that the request held a password, which the form
/// does not keep (design D8).
///
/// `machine` is the id that the form sent. A live machine with another id owns the code now, so
/// the answer is `409 E-PLT-057` and shows no form of that machine (ADR-0235 (d)).
pub(super) async fn refuse(
    state: &WebState,
    request: &PageRequest,
    (code, machine): (MachineCode, MachineId),
    sent: (InputTexts, i64, bool),
    lines: impl FnOnce(bool) -> NonEmpty<FieldError>,
) -> WebError {
    let form = match connection_form(state, request, code).await {
        Ok(form) => form,
        Err(error) => return error,
    };
    if form.machine != machine {
        return WebError::App(AppError::Plant(PlantError::ConnectionMachineMismatch {
            code,
        }));
    }
    let (texts, row_version, password_reenter) = sent;
    let t = Texts::new(state.bundles(), request.lang());
    refused(state, request, lines(form.platform.is_s7()), |errors| {
        ConnectionFormBlock {
            t,
            form: ConnectionFormView::new(t, &form, request.csrf_token(), false).sent(
                texts,
                row_version,
                password_reenter,
                errors,
            ),
        }
    })
}

/// Return the form of a saved request as markup that swaps out of band (ADR-0041 (h)).
///
/// The form comes from the output of `SetPlcConnection`, so it needs no second read after the
/// commit and it shows the state that the command saved. It holds the saved record, the new
/// `row_version`, an empty password input with the current password state, and no error line. So a
/// line of an earlier refusal does not stay, and a typed password does not stay in the input.
pub(super) fn saved_form(
    state: &WebState,
    request: &PageRequest,
    output: &SetPlcConnectionOutput,
) -> Result<String, WebError> {
    let t = Texts::new(state.bundles(), request.lang());
    let block = ConnectionFormBlock {
        t,
        form: ConnectionFormView::saved(t, output, request.csrf_token()),
    };
    block.render().map_err(|_failed| WebError::Internal {
        request_id: request.request_id(),
    })
}

/// The query string of `GET /machines/{code}/connection/edit`.
///
/// A key other than `machine_id` gives `422 E-WEB-008`, so the query can never hold the CSRF
/// token (ADR-0037 h). The form query checks the permission first (ADR-0046 (a)).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EditQuery {
    /// The id of the machine of the page that holds the link (ADR-0239 (l)).
    machine_id: Option<String>,
}

impl EditQuery {
    /// Read the id of the machine that the link named (ADR-0239 (l)).
    fn machine(&self, htmx: bool) -> Result<Option<MachineId>, WebError> {
        machine_query(self.machine_id.as_deref(), htmx)
    }
}

/// `GET /machines/{code}/connection/edit`: show the connection form of the live machine.
///
/// The query checks `MachineManage` first, so a role without the right gets `403 E-WEB-002` and
/// no form (ADR-0046 (a)). The route compares the machine of the output with the sent
/// `machine_id` and gives `409 E-PLT-059` for another machine (ADR-0239 (l)).
pub(crate) async fn edit_form(
    State(state): State<WebState>,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<EditQuery>, QueryRejection>,
    request: PageRequest,
) -> Result<Response, WebError> {
    let code = path_code(path)?;
    let values = query_values(query);
    let machine = form_machine(&values, request.is_htmx(), |query| {
        query.machine(request.is_htmx())
    });
    let sent = machine.as_ref().ok().copied().flatten();
    let read = connection_form(&state, &request, code).await;
    let form = settle_form_query(machine, read)?;
    if sent.is_some_and(|sent| sent != form.machine) {
        return Err(AppError::Plant(PlantError::MachineFormMismatch { code }).into());
    }
    values?;
    let t = Texts::new(state.bundles(), request.lang());
    let title = t.with_arg("connection-title", "code", code);
    let layout = Layout::for_session(t, &request, title, Some(NavTarget::Machines))?;
    let blocked = !request.may_run(Operation::SetPlcConnection)?;
    let page = ConnectionPage {
        machine_href: format!("/machines/{code}"),
        machine_link: t.with_arg("connection-machine-link", "code", code),
        form: ConnectionFormView::new(t, &form, layout.csrf_token.clone(), blocked),
        layout,
        t,
    };
    Ok(render(&page, request.request_id())?.into_response())
}
