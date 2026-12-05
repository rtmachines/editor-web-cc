//! `GET /machines/{code}` and `GET /machines/by-id/{uuid}`: the machine page
//! (`api.md` section 2.2, design D6 and D7, ADR-0037 d and x).
//!
//! The code finds the live machine. The identifier finds a live or an archived machine, because a
//! new machine can take the code of an archived one (A32). The page of an archived machine is
//! read-only: it has no form and no link to a route below `/machines/{code}`.

use askama::Template;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::response::{IntoResponse, Response};
use recipe_app::auth::Operation;
use recipe_app::machine_link::{GetMachineLink, GetMachineLinkInput, MachineLinkStatus};
use recipe_app::plant::{GetMachine, GetMachineInput, MachineConnection, MachineRef, MachineView};
use recipe_app::ports::LinkPolicy;
use recipe_domain::plant::{CommMode, Machine, MachineId, PlcConnection};
use serde::Deserialize;

use super::commands::RenameForm;
use super::connection::mode_key;
use super::data_block_form::DataBlockForm;
use super::link_actions::{ActionRights, LinkActions, needs_reload_hint};
use super::link_panel::LinkPanel;
use super::link_poll::{QueryPairs, answer, is_poll, shown_machine};
use super::string_encoding_form::StringEncodingForm;
use super::tree::{Scope, UnitTree};
use super::{platform_text, query_values};
use crate::error::WebError;
use crate::layout::{Layout, NavTarget};
use crate::pages::path_values::{path_code, path_machine_id, unit_path};
use crate::pages::render::{instant, render};
use crate::pages::request::PageRequest;
use crate::pages::texts::Texts;
use crate::state::WebState;

/// The query string of `GET /machines/{code}`. A key other than `archived` gives `422 E-WEB-008`.
///
/// The poll of the status part also sends `machine_id`. The poll does not read this struct, so
/// the key stays an unknown key for every other request (`link_poll`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CodeQuery {
    archived: Option<String>,
}

/// The record of the PLC connection as the page shows it: the labelled values of the platform shape.
///
/// The type solves one problem: the page shows the record and the password state, and a template
/// cannot show a password. The type holds no password and no sealed text, only the label and the
/// value of each row (R31, A47).
struct ConnectionRows {
    rows: Vec<(String, String)>,
}

impl ConnectionRows {
    /// Build the rows of `stored`. The password row of an IEC record shows the state only.
    fn new(t: Texts<'_>, stored: &MachineConnection) -> Self {
        let row = |key: &str, value: String| (t.get(key), value);
        let rows = match &stored.connection {
            PlcConnection::S7Comm { host, rack, slot } => vec![
                row("field-plc-host", host.to_string()),
                row("field-plc-rack", rack.value().to_string()),
                row("field-plc-slot", slot.value().to_string()),
                row("field-plc-comm-mode", t.get(mode_key(CommMode::S7Comm))),
            ],
            PlcConnection::Endpoint {
                host,
                port,
                address,
                mode,
                login,
            } => {
                let state = if stored.password_set {
                    "machine-connection-password-stored"
                } else {
                    "machine-connection-password-none"
                };
                let mut rows = vec![
                    row("field-plc-host", host.to_string()),
                    row("field-plc-port", port.value().to_string()),
                    row("field-plc-address", address.to_string()),
                    row("field-plc-comm-mode", t.get(mode_key(*mode))),
                ];
                if let Some(login) = login {
                    rows.push(row("field-plc-login", login.to_string()));
                }
                rows.push(row("field-plc-password", t.get(state)));
                rows
            }
        };
        Self { rows }
    }
}

/// The page `machine.html`.
///
/// The type solves one problem: one template shows a live machine with its forms and an archived
/// machine without them. The flags `can_archive`, `can_add`, `can_edit_connection`, and `form.shown` are true only for a
/// live machine and only when `PageRequest::may_run` permits the command (ADR-0113).
#[derive(Template)]
#[template(path = "machine.html")]
struct MachinePage<'a> {
    layout: Layout<'a>,
    t: Texts<'a>,
    code: String,
    name: String,
    platform: String,
    archived_at: Option<String>,
    /// The data block number of the machine, or `None` for an IEC machine or an archived S7 machine.
    db_number: Option<String>,
    /// True for the three S7 platforms. An S7 machine without a number shows `machine-db-number-none`.
    is_s7: bool,
    tree: UnitTree,
    /// The stored connection, or `None` when the machine has no record.
    connection: Option<ConnectionRows>,
    live: bool,
    can_archive: bool,
    can_add: bool,
    /// True for a live machine when `PageRequest::may_run` permits `SetPlcConnection`.
    can_edit_connection: bool,
    types_href: String,
    connection_href: String,
    recipes_href: String,
    add_href: String,
    archive_action: String,
    /// The id of the shown machine. The archive form sends it in the hidden field `machine_id` (ADR-0239 (a)).
    machine_id: MachineId,
    /// The rename form. It is shown only for a live machine and when
    /// `PageRequest::may_run` permits the rename (ADR-0113).
    form: RenameForm,
    /// The data block form. It is shown only for a live S7 machine and when
    /// `PageRequest::may_run` permits `SetMachineDataBlock` (ADR-0113).
    data_block_form: DataBlockForm,
    /// The `STRING` encoding of the machine, `Latin1` or `Utf8`.
    string_encoding: String,
    /// The encoding form. It is shown only for a live `CodesysIec` or `TwinCat3` machine without a
    /// version row, when `PageRequest::may_run` permits `SetMachineStringEncoding` (ADR-0202).
    string_encoding_form: StringEncodingForm,
    /// The status part of the link panel. It is `Some` only for a live machine (ADR-0227 (be)).
    link: Option<LinkPanel>,
    /// The action part of the link panel. It is `Some` exactly when `link` is `Some`.
    link_actions: Option<LinkActions>,
}

impl<'a> MachinePage<'a> {
    /// Build the page from the machine, the confirmed archive message, and the link panel.
    ///
    /// # Errors
    ///
    /// Returns `E-WEB-004` when the request has no session.
    fn new(
        t: Texts<'a>,
        request: &PageRequest,
        view: &MachineView,
        link: Option<LinkParts>,
    ) -> Result<Self, WebError> {
        let (link, link_actions) = match link {
            Some(parts) => (Some(parts.panel), Some(parts.actions)),
            None => (None, None),
        };
        let machine = &view.machine;
        let code = machine.code();
        let live = machine.is_live();
        let title = t.with_arg("machine-title", "code", code);
        let mut layout = Layout::for_session(t, request, title, Some(NavTarget::Machines))?;
        if let Some(path) = &view.archived {
            layout = layout.with_toast(t.with_arg("unit-archived-toast", "path", path));
        }
        let allows =
            |operation: Operation| Ok::<bool, WebError>(live && request.may_run(operation)?);
        // The tree of an archived machine shows every unit and has no link (ADR-0037 d).
        let scope = if live { Scope::Live } else { Scope::All };
        let form = RenameForm::new(
            (code, machine.id()),
            machine.name().to_string(),
            request.csrf_token(),
        )
        .shown(allows(Operation::RenameMachine)?);
        let number = machine.db_number().map(|number| number.value().to_string());
        let data_block_form = data_block_form(machine, request, number.as_deref(), live)?;
        let string_encoding_form = string_encoding_form(machine, request, view.has_version, live)?;
        Ok(Self {
            layout,
            t,
            code: code.to_string(),
            name: machine.name().to_string(),
            platform: platform_text(t, machine.platform()),
            archived_at: machine.archived_at().as_ref().map(instant),
            db_number: number,
            is_s7: machine.platform().is_s7(),
            tree: UnitTree::build(
                machine,
                scope,
                request.may_run(Operation::AddUnit)?,
                None,
                live,
            ),
            connection: view
                .connection
                .as_ref()
                .map(|stored| ConnectionRows::new(t, stored)),
            live,
            can_archive: allows(Operation::ArchiveMachine)?,
            can_add: allows(Operation::AddUnit)?,
            can_edit_connection: allows(Operation::SetPlcConnection)?,
            types_href: format!("/machines/{code}/types"),
            connection_href: format!(
                "/machines/{code}/connection/edit?machine_id={}",
                machine.id()
            ),
            recipes_href: format!("/recipes?machine={code}"),
            add_href: format!("/machines/{code}/units/new?machine_id={}", machine.id()),
            archive_action: format!("/machines/{code}/archive"),
            machine_id: machine.id(),
            form,
            data_block_form,
            string_encoding: machine.string_encoding().to_string(),
            string_encoding_form,
            link,
            link_actions,
        })
    }
}

/// Build the data block form of `machine`. It is shown only for a live S7 machine and when
/// `PageRequest::may_run` permits `SetMachineDataBlock` (ADR-0113).
fn data_block_form(
    machine: &Machine,
    request: &PageRequest,
    number: Option<&str>,
    live: bool,
) -> Result<DataBlockForm, WebError> {
    let shown =
        machine.platform().is_s7() && live && request.may_run(Operation::SetMachineDataBlock)?;
    Ok(DataBlockForm::new(
        (machine.code(), machine.id()),
        number.unwrap_or_default().to_owned(),
        request.csrf_token(),
    )
    .with_max(machine.platform().max_data_block())
    .shown(shown))
}

/// Build the encoding form of `machine`. It is shown only for a live machine of an IEC platform
/// without a version row, and when `PageRequest::may_run` permits `SetMachineStringEncoding`
/// (ADR-0113, ADR-0202).
fn string_encoding_form(
    machine: &Machine,
    request: &PageRequest,
    has_version: bool,
    live: bool,
) -> Result<StringEncodingForm, WebError> {
    let shown = live
        && !machine.platform().is_s7()
        && !has_version
        && request.may_run(Operation::SetMachineStringEncoding)?;
    Ok(StringEncodingForm::new(
        (machine.code(), machine.id()),
        machine.string_encoding().to_string(),
        request.csrf_token(),
    )
    .shown(shown))
}

/// Run `GetMachine` for `machine` and render the page.
async fn show(
    state: &WebState,
    request: &PageRequest,
    input: GetMachineInput,
) -> Result<Response, WebError> {
    let view = GetMachine::new(state.identity().app().clone())
        .execute(request.auth()?.user(), &request.meta(), input)
        .await?;
    let t = Texts::new(state.bundles(), request.lang());
    let link = link_parts(state, request, t, &view.machine).await?;
    let page = MachinePage::new(t, request, &view, link)?;
    Ok(render(&page, request.request_id())?.into_response())
}

/// The two parts of the link panel of a live machine on a full page.
///
/// The type solves one problem: the page renders the status part and the action part from one
/// snapshot of `GetMachineLink`, so the two parts cannot disagree about the active request.
struct LinkParts {
    panel: LinkPanel,
    actions: LinkActions,
}

/// Run `GetMachineLink` for a live `machine`.
///
/// The page of an archived machine has no panel, so the query does not run for it (ADR-0227 (be)).
/// The link settings are the constants of `reliability.md` section 7.11 (design D11).
async fn link_status(
    state: &WebState,
    request: &PageRequest,
    machine: &Machine,
) -> Result<Option<MachineLinkStatus>, WebError> {
    if !machine.is_live() {
        return Ok(None);
    }
    let status = GetMachineLink::new(state.identity().app().clone(), LinkPolicy::default())
        .execute(
            request.auth()?.user(),
            &request.meta(),
            GetMachineLinkInput {
                machine: machine.id(),
            },
        )
        .await?;
    Ok(Some(status))
}

/// Build the status part and the action part of the link panel of `machine`.
///
/// The action part holds the release form for an effective `unknown` request, so the status part
/// of the same page needs no hint to reload the page (ADR-0227 (bl)).
async fn link_parts(
    state: &WebState,
    request: &PageRequest,
    t: Texts<'_>,
    machine: &Machine,
) -> Result<Option<LinkParts>, WebError> {
    let Some(status) = link_status(state, request, machine).await? else {
        return Ok(None);
    };
    let rights = ActionRights::of(request)?;
    let actions = LinkActions::new(
        t,
        machine.code(),
        request.csrf_token(),
        status.active.as_ref(),
        rights,
    );
    let hint = needs_reload_hint(
        status.active.as_ref(),
        rights.release,
        actions.has_release_form(),
    );
    let panel = LinkPanel::new(t, machine.id(), &status, hint);
    Ok(Some(LinkParts { panel, actions }))
}

/// Build the status part alone, as the answer to a poll.
///
/// The answer of a poll holds no action part, so the page that polls keeps the action part that it
/// rendered. When the status part shows an `unknown` request, that action part can be older than
/// the request and hold no release form, so the status part asks for a reload when the person may
/// release the request (design D10).
pub(super) async fn link_panel(
    state: &WebState,
    request: &PageRequest,
    t: Texts<'_>,
    machine: &Machine,
) -> Result<Option<LinkPanel>, WebError> {
    let Some(status) = link_status(state, request, machine).await? else {
        return Ok(None);
    };
    let may_release = ActionRights::of(request)?.release;
    let hint = needs_reload_hint(status.active.as_ref(), may_release, false);
    Ok(Some(LinkPanel::new(t, machine.id(), &status, hint)))
}

/// `GET /machines/{code}`: show the live machine with this code.
///
/// The optional `archived` is the path of a unit that the last archive archived. The page shows
/// the success message only when the machine holds that unit archived.
///
/// A poll of the status part (`is_poll`) gets only the status part or the terminal status part.
/// It reads the key `machine_id` from the pairs of the query and ignores `archived`.
pub(crate) async fn by_code(
    State(state): State<WebState>,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<CodeQuery>, QueryRejection>,
    pairs: QueryPairs,
    request: PageRequest,
) -> Result<Response, WebError> {
    let code = path_code(path)?;
    if is_poll(&request) {
        let shown = shown_machine(pairs);
        return answer(&state, &request, MachineRef::Code(code), shown).await;
    }
    let query = query_values(query)?;
    let archived = query.archived.as_deref().map(unit_path).transpose()?;
    let input = GetMachineInput {
        machine: MachineRef::Code(code),
        archived,
    };
    show(&state, &request, input).await
}

/// `GET /machines/by-id/{uuid}`: show a live or an archived machine by its identifier.
///
/// A poll of the status part gets only the status part or the terminal status part, as on
/// `GET /machines/{code}`.
pub(crate) async fn by_id(
    State(state): State<WebState>,
    path: Result<Path<String>, PathRejection>,
    pairs: QueryPairs,
    request: PageRequest,
) -> Result<Response, WebError> {
    let id = path_machine_id(path)?;
    if is_poll(&request) {
        let shown = shown_machine(pairs);
        return answer(&state, &request, MachineRef::Id(id), shown).await;
    }
    let input = GetMachineInput {
        machine: MachineRef::Id(id),
        archived: None,
    };
    show(&state, &request, input).await
}
