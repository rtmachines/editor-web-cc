//! The items that the forms of several page modules share: the field lines, the select option, and
//! the token-only form.
//!
//! The module solves one problem: several page modules use these items, so no single page module owns
//! them. A form answer must list every bad field at once (ADR-0041 (a)). A reader of a
//! field returns `WebError::BadRequest`. [`FieldLines`] turns each of these errors into a line and
//! keeps the other errors, so the handler reads every field before it answers.

use recipe_app::error::AppError;
use recipe_app::ports::NonEmpty;
use recipe_domain::plant::MachineId;
use serde::Deserialize;

use crate::error::{FieldError, FieldReason, WebError};
use crate::pages::path_values::{bad_query, machine_id};

/// The lines of the bad fields of one form, in the order of the form.
#[derive(Default)]
pub(crate) struct FieldLines(Vec<FieldError>);

impl FieldLines {
    /// Return the value of `result`, or `default` after a field error.
    ///
    /// A field error (`WebError::BadRequest`) becomes a line. The default value only lets the
    /// handler read the next field, because [`FieldLines::into_lines`] then returns the lines.
    ///
    /// # Errors
    ///
    /// Returns every error that is not a field error at once, for example `404 E-WEB-005`.
    pub(crate) fn take_or<T>(
        &mut self,
        result: Result<T, WebError>,
        default: T,
    ) -> Result<T, WebError> {
        match result {
            Ok(value) => Ok(value),
            Err(WebError::BadRequest { field, reason }) => {
                self.push(field, reason);
                Ok(default)
            }
            Err(other) => Err(other),
        }
    }

    /// Add the line `E-WEB-008` of the field `field`.
    pub(crate) fn push(&mut self, field: &'static str, reason: FieldReason) {
        self.0.push(FieldError::bad_request(field, reason));
    }

    /// Add a line that the caller built, for example the line `E-IDN-006` of a password.
    pub(crate) fn push_line(&mut self, line: FieldError) {
        self.0.push(line);
    }

    /// Return the value of a parser, or `None` after the line `E-WEB-008` of `field`.
    ///
    /// The parser error holds the typed text, so the line keeps only the field and the reason.
    pub(crate) fn field<T, E>(
        &mut self,
        result: Result<T, E>,
        field: &'static str,
        reason: FieldReason,
    ) -> Option<T> {
        result.map_err(|_error| self.push(field, reason)).ok()
    }

    /// Return the value of a parser, or `None` after the line that `line` builds from the error.
    ///
    /// Use it when the line needs the parser error, for example the line `E-IDN-006` of a password.
    pub(crate) fn field_with<T, E>(
        &mut self,
        result: Result<T, E>,
        line: impl FnOnce(E) -> FieldError,
    ) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.push_line(line(error));
                None
            }
        }
    }

    /// Return the lines, or `None` when every field is valid.
    pub(crate) fn into_lines(self) -> Option<NonEmpty<FieldError>> {
        NonEmpty::try_from(self.0).ok()
    }

    /// Return the input of the use case when every field is valid, else every line.
    ///
    /// `input` is `None` exactly when a field failed. The last arm only keeps the function total:
    /// it gives the line of the whole form.
    ///
    /// # Errors
    ///
    /// Returns the lines of the bad fields.
    pub(crate) fn finish<T>(self, input: Option<T>) -> Result<T, NonEmpty<FieldError>> {
        match (self.into_lines(), input) {
            (None, Some(input)) => Ok(input),
            (Some(lines), _input) => Err(lines),
            (None, None) => Err(NonEmpty::new(FieldError::bad_request(
                "form",
                FieldReason::Form,
            ))),
        }
    }

    /// Return `Ok` when every field is valid, else the error with every line and no form.
    ///
    /// # Errors
    ///
    /// Returns `WebError::Fields` (`E-WEB-008`) with each line of a bad field.
    pub(crate) fn check(self) -> Result<(), WebError> {
        self.into_lines().map_or(Ok(()), |lines| {
            Err(WebError::Fields {
                lines,
                form: None,
                failure: None,
            })
        })
    }
}

/// One option of a select: the sent value and the shown text.
///
/// The text comes from the bundles or is data, for example a machine code and its name.
pub(crate) struct Choice {
    /// The value that the form sends.
    pub(crate) value: String,
    /// The text that the option shows.
    pub(crate) text: String,
}

impl Choice {
    /// Build an option from its value and its text.
    pub(crate) fn new(value: &str, text: String) -> Self {
        Self {
            value: value.to_owned(),
            text,
        }
    }
}

/// The fields of a form that carries only the CSRF token.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TokenFields {
    /// The session token. The CSRF layer checked it before the handler runs.
    #[serde(default, rename = "csrf_token")]
    _csrf_token: Option<String>,
}

/// The fields of a form that carries the CSRF token and the id of the machine that the form showed.
///
/// The archive form of a machine and the archive form of a unit send these two fields. The struct
/// solves one problem: `TokenFields` leaves a stale form free to name a reused code (ADR-0239 (a)).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MachineTokenFields {
    /// The session token. The CSRF layer checked it before the handler runs.
    #[serde(default, rename = "csrf_token")]
    _csrf_token: Option<String>,
    /// The id of the machine that the form showed (ADR-0239 (a)). The route parses it.
    #[serde(default)]
    machine_id: Option<String>,
}

impl MachineTokenFields {
    /// Read the id of the machine that the form showed (ADR-0239 (a)).
    ///
    /// # Errors
    ///
    /// Returns `WebError::BadRequest` (`E-WEB-008`) when the field is missing or malformed.
    pub(crate) fn machine(&self) -> Result<MachineId, WebError> {
        machine_id_field(self.machine_id.as_deref())
    }
}

/// Read the id of the machine that a form showed (ADR-0239 (n)).
///
/// Every form that names a machine sends its `machine_id`, so one parser gives them one line. A
/// missing field and a text that is no hyphenated UUID both give the same line.
///
/// # Errors
///
/// Returns `WebError::BadRequest` (`E-WEB-008`) for the field `machine_id` with the reason reload.
pub(crate) fn machine_id_field(sent: Option<&str>) -> Result<MachineId, WebError> {
    sent.and_then(|text| machine_id(text).ok())
        .ok_or(WebError::BadRequest {
            field: "machine_id",
            reason: FieldReason::Reload,
        })
}

/// Read the `machine_id` query value of a form request (ADR-0239 (l)).
///
/// The three form requests of the plant send the id of the machine that their page showed. A
/// request without `HX-Request` can come from a bookmark, so it may omit the value. An HTMX
/// request always comes from a page, so it never omits it. A bad value has no visible input, so
/// its line has no link (ADR-0239 (n)).
///
/// # Errors
///
/// Returns `WebError::BadQuery` (`E-WEB-008`) for the field `machine_id` with the reason reload
/// when the text is no hyphenated UUID, or when an HTMX request omits the value.
pub(crate) fn machine_query(sent: Option<&str>, htmx: bool) -> Result<Option<MachineId>, WebError> {
    let reload = || WebError::BadQuery {
        field: "machine_id",
        reason: FieldReason::Reload,
    };
    match sent {
        Some(text) => machine_id(text).map(Some).map_err(|_malformed| reload()),
        None if htmx => Err(reload()),
        None => Ok(None),
    }
}

/// Read the `machine_id` of a form request from its query string (ADR-0239 (l)).
///
/// The function solves one problem: a bad query string leaves no `machine_id` to read. An HTMX
/// request then gets the bad query error, so [`settle_form_query`] gives `422 E-WEB-008` for a code
/// without a live machine. A plain request keeps its answer and sends no id.
///
/// # Errors
///
/// Returns the error of `machine` for a good query string. Returns the error of a bad query string
/// for an HTMX request.
pub(crate) fn form_machine<T>(
    values: &Result<T, WebError>,
    htmx: bool,
    machine: impl FnOnce(&T) -> Result<Option<MachineId>, WebError>,
) -> Result<Option<MachineId>, WebError> {
    match values {
        Ok(query) => machine(query),
        Err(_bad) if htmx => Err(bad_query()),
        Err(_bad) => Ok(None),
    }
}

/// Give the answer of a form request after its form query ran (ADR-0239 (l), design D1).
///
/// The function solves one problem: the form query checks the permission first, so a bad
/// `machine_id` can answer only after it. A bad value gives `E-WEB-008` when the query succeeded and
/// when it found no live machine. The refusal of the permission, a storage fault, and every other
/// error of the query keep their own answer.
///
/// # Errors
///
/// Returns the bad `machine_id` when `read` succeeded or gave `E-WEB-005`. Returns the error of
/// `read` in every other case.
pub(crate) fn settle_form_query<T>(
    sent: Result<Option<MachineId>, WebError>,
    read: Result<T, WebError>,
) -> Result<T, WebError> {
    match (sent, read) {
        (Err(bad), Ok(_form)) => Err(bad),
        (Err(bad), Err(WebError::App(AppError::NotFound { .. }))) => Err(bad),
        (_sent, read) => read,
    }
}
