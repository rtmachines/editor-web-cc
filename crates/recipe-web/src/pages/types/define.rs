//! The commands of the UDT form: `POST /machines/{code}/types` and
//! `POST /machines/{code}/types/{name}/revisions` (`api.md` section 2.3, design D6 and D8).
//!
//! A body with `add=1` runs the query `GetUdtForm` and defines no type. It answers `200` with the
//! form, the sent rows, and one more empty row. Any other body runs the command `DefineUdt`.
//!
//! Every body sends the hidden field `machine_id`. The handler parses it before `add`. The command
//! compares it with the machine of the URL (ADR-0239 (b)).
//!
//! Before the command, the handler reads the name and every member row. A body with bad inputs
//! gets one line for each of them at once (ADR-0041 (a)). An HTMX answer also swaps the form out
//! of band with the sent texts and a line under each bad input (ADR-0041 (e)). A domain error of
//! `DefineUdt` gets the same form with only its line, for example `E-PLT-021` under a member row.

use axum::extract::rejection::{FormRejection, PathRejection};
use axum::extract::{Form, Path, State};
use axum::http::HeaderValue;
use axum::http::header::HeaderName;
use axum::response::Response;
use recipe_app::auth::UdtFormPurpose;
use recipe_app::error::AppError;
use recipe_app::plant::{
    DefineUdt, DefineUdtInput, DefineUdtMode, GetUdtForm, UdtForm, UdtFormInput,
};
use recipe_app::ports::NonEmpty;
use recipe_domain::plant::limits::MAX_MEMBERS;
use recipe_domain::plant::{
    BaseExpr, DerivedTypeReason, MachineCode, MachineId, MemberName, PlantError, TypeExpr,
    TypeName, is_iec_reserved_member_name,
};

use super::form::{Shown, refused_form, respond};
use super::form_rows::{SentForm, SentRow, read};
use super::{revision_href, type_href};
use crate::error::{FieldError, FieldReason, RowField, WebError};
use crate::pages::PageRequest;
use crate::pages::draft_reply::refusal_lines;
use crate::pages::form_fields::machine_id_field;
use crate::pages::path_values::{flag, path_code, path_code_type};
use crate::pages::render::see_other_path;
use crate::state::WebState;

/// The name that no struct can have, because the route `/types/new` would hide its page
/// (ADR-0037 y).
const RESERVED_NAME: &str = "new";

/// The header that keeps the address bar on the URL of the form.
const HX_PUSH_URL: HeaderName = HeaderName::from_static("hx-push-url");

/// What the command defines: a new struct, or the next revision of the struct that the URL names.
enum Target {
    /// `POST /machines/{code}/types`. The name comes from the body.
    New,
    /// `POST /machines/{code}/types/{name}/revisions`. The name comes from the URL.
    Revision(TypeName),
}

impl Target {
    /// Return the struct that the form copies: the struct of a revision, and none for a new one.
    fn from(&self) -> Option<TypeName> {
        match self {
            Self::New => None,
            Self::Revision(name) => Some(name.clone()),
        }
    }
}

/// Build the error of a form that holds more member rows than `type.max_members`.
const fn member_count() -> WebError {
    WebError::BadRequest {
        field: "members",
        reason: FieldReason::MemberCount,
    }
}

/// Read the name of a new struct.
///
/// A missing name is a form error. The name `new` and a text that is not a `TypeName` give the
/// reason `TypeName`. Each line names the field `type_name`.
///
/// # Errors
///
/// Returns the line `E-WEB-008` of the field `type_name`.
fn new_name(text: Option<&str>) -> Result<TypeName, FieldError> {
    let bad = |reason| FieldError::bad_request("type_name", reason);
    let text = text.ok_or_else(|| bad(FieldReason::Form))?;
    if text == RESERVED_NAME {
        return Err(bad(FieldReason::TypeName));
    }
    TypeName::parse(text).map_err(|_reason| bad(FieldReason::TypeName))
}

/// Read one member row. A row with an empty name and an empty type gives `None`.
///
/// The row checks both inputs, so it can give two lines (ADR-0041 (a)). An empty input gives the
/// reason `MemberRows`. A name that is not a `MemberName` gives the reason `MemberName`. A type
/// that is not a `TypeExpr` gives the error of the domain (`E-PLT-013`) under the type input,
/// because the type expression has its own code. The lines keep the order name, then type.
///
/// # Errors
///
/// Returns the line of each bad input of the row.
fn member_input(
    row: u16,
    sent: &SentRow,
) -> Result<Option<(MemberName, TypeExpr)>, Vec<FieldError>> {
    if sent.name.is_empty() && sent.type_text.is_empty() {
        return Ok(None);
    }
    let name = if sent.name.is_empty() {
        Err(FieldError::bad_row(
            row,
            RowField::Name,
            FieldReason::MemberRows,
        ))
    } else {
        MemberName::parse(&sent.name)
            .map_err(|_reason| FieldError::bad_row(row, RowField::Name, FieldReason::MemberName))
    };
    let type_expr = if sent.type_text.is_empty() {
        Err(FieldError::bad_row(
            row,
            RowField::Type,
            FieldReason::MemberRows,
        ))
    } else {
        let type_input = format!("members-{row}-{}", RowField::Type.id_suffix());
        TypeExpr::parse(&sent.type_text)
            .map_err(|error| FieldError::plant(&error, Some(type_input)))
    };
    match (name, type_expr) {
        (Ok(name), Ok(type_expr)) => Ok(Some((name, type_expr))),
        (name, type_expr) => Err(name.err().into_iter().chain(type_expr.err()).collect()),
    }
}

/// Read every member row and skip the empty ones.
///
/// The number of a row counts every row of the form, also the empty ones, so an error names the
/// row that the user sees.
///
/// # Errors
///
/// Returns the lines of every bad row, in the order of the rows.
fn member_inputs(rows: &[SentRow]) -> Result<Vec<(MemberName, TypeExpr)>, Vec<FieldError>> {
    let mut members = Vec::with_capacity(rows.len());
    let mut lines = Vec::new();
    for (index, sent) in rows.iter().enumerate() {
        let Ok(row) = u16::try_from(index) else {
            lines.push(FieldError::bad_request("members", FieldReason::MemberCount));
            break;
        };
        match member_input(row, sent) {
            Ok(member) => members.extend(member),
            Err(row_lines) => lines.extend(row_lines),
        }
    }
    if lines.is_empty() {
        Ok(members)
    } else {
        Err(lines)
    }
}

/// Read the name and every member row of the command (ADR-0041 (a)).
///
/// # Errors
///
/// Returns the line of the name first, then the lines of the rows.
fn define_input(
    (code, machine): (MachineCode, MachineId),
    target: &Target,
    rows: &[SentRow],
    name: Option<&str>,
) -> Result<DefineUdtInput, NonEmpty<FieldError>> {
    let mut lines = Vec::new();
    let named = match target {
        Target::New => new_name(name)
            .map(|name| (name, DefineUdtMode::New))
            .map_err(|line| lines.push(line))
            .ok(),
        Target::Revision(name) => Some((name.clone(), DefineUdtMode::Revision)),
    };
    let members = member_inputs(rows)
        .map_err(|row_lines| lines.extend(row_lines))
        .ok();
    match (NonEmpty::try_from(lines), named, members) {
        (Err(_none), Some((name, mode)), Some(members)) => Ok(DefineUdtInput {
            code,
            machine,
            name,
            members,
            mode,
        }),
        (Ok(lines), _named, _members) => Err(lines),
        // A failed part always adds its line, so this arm only keeps the match total.
        (Err(_none), _named, _members) => Err(NonEmpty::new(FieldError::bad_request(
            "form",
            FieldReason::Form,
        ))),
    }
}

/// Return the `id` of a member input: the name or the type input of the row `row`.
fn row_input(row: usize, field: RowField) -> String {
    format!("members-{row}-{}", field.id_suffix())
}

/// Return the row with the member name `member`, after `skip` earlier rows with that name.
fn member_row(rows: &[SentRow], member: &MemberName, skip: usize) -> Option<usize> {
    rows.iter()
        .enumerate()
        .filter(|(_row, sent)| MemberName::parse(&sent.name).is_ok_and(|name| name == *member))
        .nth(skip)
        .map(|(row, _sent)| row)
}

/// Return the input that the defined struct itself causes to be refused with `E-PLT-013`.
///
/// `ReservedName` names the name input of a new struct. A revision has no name input. The reason
/// `ReservedMemberName` names the name input of the first row with a reserved member name.
/// `TooFewMembers` and any other reason name no input (ADR-0050 (d)).
fn defined_struct_input(
    reason: DerivedTypeReason,
    target: &Target,
    rows: &[SentRow],
) -> Option<String> {
    match reason {
        DerivedTypeReason::ReservedName => {
            matches!(target, Target::New).then(|| "type_name".to_owned())
        }
        DerivedTypeReason::ReservedMemberName => rows
            .iter()
            .position(|sent| {
                MemberName::parse(&sent.name)
                    .is_ok_and(|member| is_iec_reserved_member_name(member.as_str()))
            })
            .map(|row| row_input(row, RowField::Name)),
        _other => None,
    }
}

/// Return the type input of the member row that a refused struct name `type_expr` points at.
///
/// An exact match comes first: a row whose type text parses to the text `type_expr`. A refused
/// stored struct gives only its bare name, for example `ST_Old`, and no revision. Then the rows
/// whose base type is the struct `type_expr` match, also as the element of an array. The reason
/// `ReservedName` depends on the name only, so the first matching row is always the refused row.
/// For any other reason, the stored members of one revision decide. When the matching rows name
/// more than one revision, the web layer cannot see which revision is refused and names no input
/// (ADR-0050 (d)). Otherwise it names the first such row.
fn type_row(rows: &[SentRow], type_expr: &str, reason: DerivedTypeReason) -> Option<String> {
    let parsed: Vec<Option<TypeExpr>> = rows
        .iter()
        .map(|sent| TypeExpr::parse(&sent.type_text).ok())
        .collect();
    let exact = parsed.iter().position(|expr| {
        expr.as_ref()
            .is_some_and(|expr| expr.to_string() == type_expr)
    });
    if let Some(row) = exact {
        return Some(row_input(row, RowField::Type));
    }
    let mut named =
        parsed
            .iter()
            .enumerate()
            .filter_map(|(row, expr)| match expr.as_ref()?.base() {
                BaseExpr::Udt { name, revision } if name.as_str() == type_expr => {
                    Some((row, *revision))
                }
                _other => None,
            });
    let (first_row, first_revision) = named.next()?;
    let depends_on_name_only = reason == DerivedTypeReason::ReservedName;
    (depends_on_name_only || named.all(|(_row, revision)| revision == first_revision))
        .then(|| row_input(first_row, RowField::Type))
}

/// Return the input that a refused `DefineUdt` names (ADR-0041 (e)).
///
/// `E-PLT-015` names the name input of a new struct. `E-PLT-021` names the second row with the
/// member name. `E-PLT-006` names the type input of the first matching row.
/// `E-PLT-013` names the input of the defined struct when `type_expr` is its name (`defined`).
/// Otherwise `type_row` names the type input of the row of a refused referenced struct. There,
/// `type_expr` is the full type text or only the bare struct name. The reason `ReservedName` names
/// the first matching row, even when the rows name several revisions. Any other error names no
/// input, for example `E-PLT-052` of an unchanged revision (ADR-0159 (f)).
fn refused_input(
    error: &AppError,
    target: &Target,
    defined: &TypeName,
    rows: &[SentRow],
) -> Option<String> {
    let AppError::Plant(error) = error else {
        return None;
    };
    match error {
        PlantError::DuplicateTypeName { .. } => {
            matches!(target, Target::New).then(|| "type_name".to_owned())
        }
        PlantError::DuplicateMemberName { member, .. } => {
            member_row(rows, member, 1).map(|row| row_input(row, RowField::Name))
        }
        PlantError::MemberTypeNotOnPlatform { member, .. } => {
            member_row(rows, member, 0).map(|row| row_input(row, RowField::Type))
        }
        PlantError::DerivedTypeInvalid { type_expr, reason }
            if *type_expr == defined.to_string() =>
        {
            defined_struct_input(*reason, target, rows)
        }
        PlantError::DerivedTypeInvalid { type_expr, reason } => type_row(rows, type_expr, *reason),
        _other => None,
    }
}

/// Run the query `GetUdtForm` with the purpose `DefineUdt`.
///
/// The query checks the permission of `DefineUdt` first. It gives the proposals and checks that
/// the machine and the struct `from` exist. The id `machine` is the checked id of the form. The
/// query compares it with the live machine before it reads `from`. It gives `E-PLT-059` for another
/// machine (ADR-0239 (d)). The first call of a route has no id yet, because the route parses the
/// form after the permission. It has no `from` either, so an old revision form that names a struct
/// of an archived machine gets `E-PLT-059` and not `E-WEB-005`.
async fn udt_form(
    state: &WebState,
    request: &PageRequest,
    code: MachineCode,
    (machine, from): (Option<MachineId>, Option<TypeName>),
) -> Result<UdtForm, WebError> {
    Ok(GetUdtForm::new(state.identity().app().clone())
        .execute(
            request.auth()?.user(),
            &request.meta(),
            UdtFormInput {
                purpose: UdtFormPurpose::DefineUdt,
                code,
                machine,
                from,
            },
        )
        .await?)
}

/// Compare the machine of the first form query with the id that the form sent (ADR-0239 (d)).
///
/// The function solves one problem: the first form query runs before the route reads the form, so
/// only this compare finds an old form that names a machine with a reused code.
///
/// # Errors
///
/// Returns `E-PLT-059` (`PlantError::MachineFormMismatch`) when the live machine has another id.
fn same_machine(first: &UdtForm, (code, sent): (MachineCode, MachineId)) -> Result<(), WebError> {
    if first.machine.id() == sent {
        return Ok(());
    }
    Err(AppError::Plant(PlantError::MachineFormMismatch { code }).into())
}

/// Build the error of a body with bad inputs: every line and the form with the sent texts.
///
/// The error of `GetUdtForm` wins, for example `403 E-WEB-002` for a role without the right.
async fn refuse(
    state: &WebState,
    request: &PageRequest,
    (code, machine, target, sent): (MachineCode, MachineId, &Target, SentForm),
    lines: NonEmpty<FieldError>,
) -> WebError {
    let form = match udt_form(state, request, code, (Some(machine), target.from())).await {
        Ok(form) => form,
        Err(error) => return error,
    };
    let shown = Shown {
        machine,
        type_name: sent.name.unwrap_or_default(),
        rows: sent.rows,
        focus_last: false,
    };
    refused_form(state, request, (form, shown), lines)
}

/// Answer a body with `add=1`: show the form with the sent rows and one empty row.
///
/// The function defines no type. It runs the query `GetUdtForm` for the proposals and for the
/// check that the machine and the struct exist. The answer sets `HX-Push-Url: false`, so the
/// address bar keeps the URL of the form. The form holds the sent `machine_id`, and the query
/// compares it with the live machine (ADR-0239 (a), (d)).
async fn add_row(
    state: &WebState,
    request: &PageRequest,
    (code, machine): (MachineCode, MachineId),
    (target, sent): (&Target, SentForm),
) -> Result<Response, WebError> {
    let mut rows = sent.rows;
    if rows.len() >= MAX_MEMBERS {
        return Err(member_count());
    }
    rows.push(SentRow {
        name: String::new(),
        type_text: String::new(),
    });
    let form = udt_form(state, request, code, (Some(machine), target.from())).await?;
    let shown = Shown {
        machine,
        type_name: sent.name.unwrap_or_default(),
        rows,
        focus_last: true,
    };
    let mut response = respond(state, request, form, shown)?;
    response
        .headers_mut()
        .insert(HX_PUSH_URL, HeaderValue::from_static("false"));
    Ok(response)
}

/// Run the command `DefineUdt` and redirect to the page of the new struct or revision.
async fn define(
    state: &WebState,
    request: &PageRequest,
    (code, machine): (MachineCode, MachineId),
    (target, sent): (Target, SentForm),
) -> Result<Response, WebError> {
    let input = match define_input((code, machine), &target, &sent.rows, sent.name.as_deref()) {
        Ok(input) => input,
        Err(lines) => {
            return Err(refuse(state, request, (code, machine, &target, sent), lines).await);
        }
    };
    let (name, mode) = (input.name.clone(), input.mode);
    let result = DefineUdt::new(state.identity().app().clone())
        .execute(request.auth()?.user(), &request.meta(), input)
        .await;
    let defined = match result {
        Ok(defined) => defined,
        Err(error) => {
            let named = |refusal: &AppError| refused_input(refusal, &target, &name, &sent.rows);
            return Err(match refusal_lines(error, named) {
                Ok(lines) => refuse(state, request, (code, machine, &target, sent), lines).await,
                Err(other) => other,
            });
        }
    };
    let location = match mode {
        DefineUdtMode::New => type_href(code, &name),
        DefineUdtMode::Revision => revision_href(code, &name, defined.revision),
    };
    see_other_path(&location, request.request_id(), [])
}

/// Read the body and run the query or the command that it asks for.
///
/// The function parses `machine_id` before `add`, so a bad `add` without `machine_id` names the
/// machine (design D1). Then it compares the id with the machine of `first`, the output of the
/// first form query. A bad `add` with the id of an old machine gets `E-PLT-059` (ADR-0239 (d)).
async fn run(
    state: &WebState,
    request: &PageRequest,
    (code, first): (MachineCode, &UdtForm),
    (target, pairs): (Target, &[(String, String)]),
) -> Result<Response, WebError> {
    let sent = read(pairs)?;
    let machine = machine_id_field(sent.machine_id.as_deref())?;
    same_machine(first, (code, machine))?;
    if flag("add", sent.add.as_deref())? {
        add_row(state, request, (code, machine), (&target, sent)).await
    } else {
        define(state, request, (code, machine), (target, sent)).await
    }
}

/// `POST /machines/{code}/types`: define a new struct, or add a member row with `add=1`.
pub(super) async fn define_new(
    State(state): State<WebState>,
    path: Result<Path<String>, PathRejection>,
    request: PageRequest,
    form: Result<Form<Vec<(String, String)>>, FormRejection>,
) -> Result<Response, WebError> {
    let code = path_code(path)?;
    // The form query checks the permission of `DefineUdt` before the fields are read (ADR-0046).
    let first = udt_form(&state, &request, code, (None, None)).await?;
    let Form(pairs) = form?;
    run(&state, &request, (code, &first), (Target::New, &pairs)).await
}

/// `POST /machines/{code}/types/{name}/revisions`: define the next revision of a struct, or add a
/// member row with `add=1`.
///
/// The name comes from the URL. A field `name` in the body does not change it.
pub(super) async fn define_revision(
    State(state): State<WebState>,
    path: Result<Path<(String, String)>, PathRejection>,
    request: PageRequest,
    form: Result<Form<Vec<(String, String)>>, FormRejection>,
) -> Result<Response, WebError> {
    let (code, name) = path_code_type(path)?;
    let target = Target::Revision(name);
    // The form query checks the permission of `DefineUdt` before the fields are read (ADR-0046).
    // The first query has no `from`: the compare of the id comes before the read of the struct.
    let first = udt_form(&state, &request, code, (None, None)).await?;
    let Form(pairs) = form?;
    run(&state, &request, (code, &first), (target, &pairs)).await
}
