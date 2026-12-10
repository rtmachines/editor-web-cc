//! `POST .../parameters/{key}/definition`: the save of the edit form (`api.md` section 2.6,
//! design D7, ADR-0039 (i), ADR-0041 (h)).
//!
//! A valid HTMX save gets the new definition for `#parameter-summary`, the toast, the empty
//! `#error-panel`, and the clean form out of band with the stored texts and the new `row_version`.
//! A save without HTMX gets `303` to the parameter page.

use askama::Template;
use axum::extract::rejection::{PathRejection, RawFormRejection};
use axum::extract::{Path, RawForm, State};
use axum::response::{Html, Response};
use recipe_app::auth::ParameterFormPurpose;
use recipe_app::recipe::{
    DraftOutput, ParameterForm, ParameterView, RetypeInput, UpdateParameterDefinition,
    UpdateParameterDefinitionInput,
};
use recipe_domain::audit::RequestId;
use recipe_domain::plant::{LeafClass, TypeNode};
use recipe_domain::recipe::{LeafTexts, LimitList, ParameterKey, ValueInput};

use super::definition::Definition;
use super::fields::{FieldSet, SentFields, read_form};
use super::form_view::{ParameterFormFragment, ParameterFormView, Place};
use super::page::{read_parameter, stored_shown};
use super::path_parameter;
use super::prepare::{Prepared, Ready, prepare};
use super::reply::{Ctx, Target, failed, load};
use super::summary::{SummaryFragment, SummaryView};
use super::translations::{TranslationsBase, TranslationsBaseFragment};
use crate::error::{FieldReason, FormErrors, WebError, counted_len};
use crate::pages::draft_reply::{success, with_change_number, with_form};
use crate::pages::render::see_other_path;
use crate::pages::request::PageRequest;
use crate::pages::saved_notice::saved_notice;
use crate::state::WebState;

/// Return true when the sent `type` equals the stored type text.
fn same_type(form: &ParameterForm, definition: &Definition) -> bool {
    form.type_text.as_deref() == Some(definition.type_expr.to_string().as_str())
}

/// Return true when the request keeps the stored value and limits (design D1, ADR-0029).
///
/// Three facts must hold. The sent `type` equals the stored type text. The request has no value
/// field. The request has no limit row. The edit form always sends the fields, so only another
/// client meets this case.
fn keeps_value(form: &ParameterForm, definition: &Definition, sent: &SentFields) -> bool {
    same_type(form, definition) && sent.values().is_empty() && sent.limits().is_empty()
}

/// Return true when a leaf of `node` takes a limit. A `BOOL` or `CHAR` leaf takes none.
fn takes_limit(node: &TypeNode) -> bool {
    match node {
        TypeNode::Leaf { leaf_class, .. } => {
            !matches!(leaf_class, LeafClass::Bool | LeafClass::Char)
        }
        TypeNode::Array { element, .. } => takes_limit(element),
        TypeNode::Struct { members, .. } => {
            members.iter().any(|(_name, member)| takes_limit(member))
        }
    }
}

/// Check that the value fields and the limit fields come as a pair (ADR-0213 (i), design D5).
///
/// The rule applies when the type does not change. A type change needs both parts, and the
/// command checks them. A type without a leaf that takes a limit has no limit fields.
///
/// # Errors
///
/// Returns one line `E-WEB-008` when the request has one part alone. The use case does not run.
fn check_pair(
    form: &ParameterForm,
    definition: &Definition,
    sent: &SentFields,
) -> Result<(), WebError> {
    if !same_type(form, definition) {
        return Ok(());
    }
    let has_values = !sent.values().is_empty();
    let has_limits = !sent.limits().is_empty();
    let wants_limits = form
        .preview
        .as_ref()
        .is_some_and(|tree| takes_limit(tree.root()));
    if (has_values && !has_limits && wants_limits) || (has_limits && !has_values) {
        return Err(WebError::BadRequest {
            field: "form",
            reason: FieldReason::Form,
        });
    }
    Ok(())
}

/// Build the input of `UpdateParameterDefinition`. `retype` is `None` when the value is kept.
fn update_input(
    target: &Target,
    key: ParameterKey,
    definition: Definition,
    retype: Option<(LeafTexts, LimitList)>,
) -> UpdateParameterDefinitionInput {
    UpdateParameterDefinitionInput {
        reference: target.reference.clone(),
        number: target.number,
        expected_row_version: definition.row_version,
        key,
        unit_path: definition.unit_path,
        tag: definition.tag,
        name_en: definition.name_en,
        description_en: definition.description_en,
        type_expr: definition.type_expr,
        s7_address: definition.s7_address,
        ordinal: definition.ordinal,
        retype: retype.map(|(value, limits)| RetypeInput {
            value: ValueInput::Texts(value),
            limits,
        }),
        plc_symbol: definition.plc_symbol,
    }
}

/// Join the summary, the clean form, and the base block into the body of a saved answer.
///
/// The function solves one problem: the clean form can be 1 MiB, and `push_str` doubles a buffer.
/// It counts the three parts, reserves their sum, and renders each part into that buffer, so the
/// capacity equals the length (design D3, ADR-0223). It takes built templates, so it does no I/O.
///
/// # Errors
///
/// Returns `WebError::Internal` (`E-WEB-010`) when a part cannot render or the form fails the
/// check of `with_form`.
pub(super) fn saved_body<S: Template, F: Template, B: Template>(
    (summary, form, base): (&S, &F, &B),
    request_id: RequestId,
) -> Result<Html<String>, WebError> {
    let defect = |_failed: askama::Error| WebError::Internal { request_id };
    let length = [counted_len(summary), counted_len(form), counted_len(base)]
        .into_iter()
        .try_fold(0_usize, |sum, part| {
            part.map_err(defect).and_then(|bytes| {
                sum.checked_add(bytes)
                    .ok_or(WebError::Internal { request_id })
            })
        })?;
    let mut text = String::with_capacity(length);
    summary.render_into(&mut text).map_err(defect)?;
    let Html(mut text) = with_form(Html(text), form, request_id)?;
    base.render_into(&mut text).map_err(defect)?;
    Ok(Html(text))
}

/// Return the address of the page of the parameter `key` of the target version.
fn parameter_href(ctx: Ctx<'_>, key: ParameterKey) -> String {
    format!("{}/parameters/{key}", ctx.target.version_href())
}

/// Answer a valid save: the summary and the clean form, or `303` to the page without HTMX.
///
/// The clean form reads the parameter again, so it shows the canonical texts of the store and not
/// the sent texts, for example `1.5` for `1.50` (ADR-0041 (h), ADR-0039 (c), A43).
async fn saved(
    ctx: Ctx<'_>,
    (form, definition): (&ParameterForm, &Definition),
    (key, output): (ParameterKey, DraftOutput),
) -> Result<Response, WebError> {
    if !ctx.request.is_htmx() {
        let page = parameter_href(ctx, key);
        return see_other_path(&page, ctx.request.request_id(), []);
    }
    let stored = read_parameter(ctx).await;
    committed_answer(ctx, (form, definition), (key, output), stored)
}

/// Build the whole answer of a committed save, or the saved notice when that fails.
///
/// The function solves one problem: the command is committed, so a fault of the read or of a
/// render must not hide the change. Every error of the read, of `stored_shown`, and of
/// `saved_body` goes to `saved_notice`, which writes the one `WARN` line (ADR-0245 (a), (e)).
///
/// # Errors
///
/// Returns the error of `saved_notice`, for example when its template cannot render.
pub(super) fn committed_answer(
    ctx: Ctx<'_>,
    (form, definition): (&ParameterForm, &Definition),
    (key, output): (ParameterKey, DraftOutput),
    stored: Result<ParameterView, WebError>,
) -> Result<Response, WebError> {
    let page = parameter_href(ctx, key);
    let built = stored.and_then(|view| saved_answer(ctx, (form, definition), (key, output), &view));
    match built {
        Ok(response) => Ok(response),
        Err(fault) => {
            let request_id = ctx.request.request_id();
            let row_version = Some(output.row_version);
            saved_notice(true, request_id, ctx.texts(), &fault, &page, row_version)
        }
    }
}

/// Render the summary, the clean form, and the base block of the stored parameter `view`.
fn saved_answer(
    ctx: Ctx<'_>,
    (form, definition): (&ParameterForm, &Definition),
    (key, output): (ParameterKey, DraftOutput),
    view: &ParameterView,
) -> Result<Response, WebError> {
    let request = ctx.request;
    let request_id = request.request_id();
    let t = ctx.texts();
    let sentence = t.with_arg("parameter-saved", "tag", &definition.tag);
    let toast = with_change_number(t, &sentence, &output);
    let summary = SummaryFragment {
        t,
        summary: SummaryView::saved(key, definition, toast),
    };
    let mut clean = stored_shown(ctx, view)?;
    // `HX-Trigger` sends this `row_version`. A newer write of another user then gives a conflict.
    clean.texts.row_version = output.row_version.to_string();
    let csrf = request.csrf_token();
    let place = (clean, Place::OutOfBand);
    let view = ParameterFormView::new(t, form, place, csrf, FormErrors::default());
    let form = ParameterFormFragment { t, form: view };
    // The base block of the translations follows the new English texts (ADR-0111 (i)). No row.
    let base = TranslationsBase {
        name_en: definition.name_en.to_string(),
        description_en: definition.description_en.to_string(),
    };
    let base = TranslationsBaseFragment { t, base };
    let body = saved_body((&summary, &form, &base), request_id)?;
    success(&output, body, request_id)
}

/// `POST .../parameters/{key}/definition`: save the definition, the value, and the limits.
///
/// `fields=1`, `limit_mode`, and a changed type show the form again and write nothing.
pub(crate) async fn save(
    State(state): State<WebState>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    request: PageRequest,
    form: Result<RawForm, RawFormRejection>,
) -> Result<Response, WebError> {
    let target = path_parameter(path)?;
    let ctx = Ctx {
        state: &state,
        request: &request,
        target: &target,
    };
    // The form query checks the permission of `UpdateParameterDefinition` before the fields are
    // read (ADR-0046).
    load(
        ctx,
        ParameterFormPurpose::UpdateParameterDefinition,
        None,
        None,
    )
    .await?;
    let sent = read_form(form, FieldSet::Parameter)?;
    let key = target.key.ok_or(WebError::Internal {
        request_id: request.request_id(),
    })?;
    let Ready {
        form,
        definition,
        previewed,
        value,
        limits,
    } = match prepare(ctx, &sent).await? {
        Prepared::Answer(answer) => return Ok(answer),
        Prepared::Ready(ready) => *ready,
    };
    check_pair(&form, &definition, &sent)?;
    let retype = (!keeps_value(&form, &definition, &sent)).then_some((value, limits));
    let input = update_input(&target, key, definition.clone(), retype);
    let result = UpdateParameterDefinition::new(state.identity().app().clone())
        .execute(request.auth()?.user(), &request.meta(), input)
        .await;
    match result {
        Ok(output) => saved(ctx, (&form, &definition), (key, output)).await,
        Err(error) => Err(failed(ctx, (&form, &sent, previewed.as_ref()), error).await),
    }
}
