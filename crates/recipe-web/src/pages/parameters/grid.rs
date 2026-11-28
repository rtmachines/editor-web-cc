//! The leaf grid of a parameter: one row per leaf with its value and its limits (design D8,
//! ADR-0039 (j) to (n)).
//!
//! The module solves one problem: askama refuses a recursive macro, so a template cannot walk a
//! type tree. [`GridView::build`] walks the tree once and returns a flat list of rows in preorder.
//! The macros of `components/grid.html` write each row. The view also gives the `id` of the input
//! of each fault, so each error line stands under its input (design D9, ADR-0039 (n)).

use std::collections::{BTreeMap, BTreeSet};

use askama::Template;
use recipe_domain::plant::{LeafPath, LeafSegment, TypeTree};
use recipe_domain::recipe::{PrecisionField, RecipeError, RuleField};

use crate::error::{FormErrors, leaf_of};
use crate::pages::Texts;

#[cfg(test)]
pub(crate) mod build_count;
#[cfg(test)]
mod fault_tests;
#[cfg(test)]
mod index_level_tests;
#[cfg(test)]
mod input_id_tests;
#[cfg(test)]
mod limit_tests;
mod limits;
#[cfg(test)]
mod size_tests;
mod texts;
use texts::{HintId, TypeText};
#[cfg(test)]
mod type_level_tests;
mod walk;

pub(crate) use limits::{LimitTexts, ValueTexts};

/// What a grid shows: the tree, the texts of the inputs, and the pressed mode button.
pub(crate) struct GridSource<'a> {
    /// The type tree of the shown value.
    pub(crate) tree: &'a TypeTree,
    /// The text of each value input: the stored texts or the sent texts.
    pub(crate) values: ValueTexts,
    /// The limit rows: the stored limits or the sent rows.
    pub(crate) limits: Vec<LimitTexts>,
    /// The type level of the pressed mode button (`limit_mode`), if any (ADR-0223).
    pub(crate) toggle: Option<&'a LeafPath>,
    /// The number of elements in one group (`form.array_chunk`). Zero gives no group.
    pub(crate) chunk: usize,
    /// The text of the row of a primitive parameter, whose leaf path is empty: the tag.
    pub(crate) root_label: String,
}

/// The leaf grid of one parameter (design D8).
pub(crate) struct GridView {
    /// The hints above the grid, one per class of leaves, in the order of the first leaf.
    pub(crate) hints: Vec<GridHint>,
    /// The bodies of the table. A group of a large array is one body (ADR-0039 (l)).
    pub(crate) bodies: Vec<GridBody>,
    /// The text of the row header of a primitive parameter, whose leaf path is empty.
    pub(crate) root_label: String,
    /// The `id` of the inputs of each leaf path, by the text of the path.
    ids: BTreeMap<String, LeafIds>,
}

/// The kind of input that a fault of a leaf names (ADR-0039 (n)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LeafInput {
    /// The value input of the leaf.
    Value,
    /// The first limit input of the limit row of the leaf: the minimum or the maximum length.
    Limit,
    /// The `max` input of the limit row of the leaf. A row without it has none.
    LimitMax,
    /// The `max_length` input of the limit row of the leaf. Only a `String` leaf has one.
    LimitMaxLength,
}

/// The field of a limit row that one limit input holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LimitField {
    /// The minimum of a numeric or time leaf.
    Min,
    /// The maximum of a numeric or time leaf.
    Max,
    /// The maximum length of a string leaf.
    MaxLength,
}

impl std::fmt::Display for LimitField {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(match self {
            Self::Min => "min",
            Self::Max => "max",
            Self::MaxLength => "max_length",
        })
    }
}

/// The `id` of one input, as numbers. It replaces a `String` for each input of the grid, so a row
/// of the walk holds 16 B and not a heap text (change `grid-build-memory`, D6).
///
/// `Display` writes the text of the HTML: `value-<n>` or `limits-<i>-<field>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum InputId {
    /// The value input `value-<n>`. `n` is the index of the leaf in preorder.
    Value(usize),
    /// The limit input `limits-<i>-<field>`. `i` is the number of the limit row.
    Limit {
        /// The number of the limit row.
        index: usize,
        /// The field of the row that the input holds.
        field: LimitField,
    },
}

impl std::fmt::Display for InputId {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Value(number) => write!(out, "value-{number}"),
            Self::Limit { index, field } => write!(out, "limits-{index}-{field}"),
        }
    }
}

/// The `id` of the value input and of each limit input of one leaf path.
#[derive(Default)]
struct LeafIds {
    value: Option<InputId>,
    limit: Option<InputId>,
    limit_max: Option<InputId>,
    limit_max_length: Option<InputId>,
}

/// Return the `id` of the limit input `field` of the limit row number `index`.
///
/// An example is `limits-0-min`. The walk of the grid and the lines of a sent limit row both
/// build the `id` here, so the line and its input cannot differ.
pub(crate) const fn limit_input_id(index: usize, field: LimitField) -> InputId {
    InputId::Limit { index, field }
}

/// One hint above the grid. Each input of its class names it in `aria-describedby`.
pub(crate) struct GridHint {
    /// The hint, whose `Display` is the fixed `id`, for example `grid-hint-integer`.
    pub(crate) id: HintId,
    /// The sentence of the hint in the UI language.
    pub(crate) text: String,
}

/// One `tbody` of the grid.
pub(crate) struct GridBody {
    /// The `id` of a group, for example `grid-group-0`. Empty for a body that is not a group.
    pub(crate) id: String,
    /// True when the group is closed. An input in a closed group still submits.
    pub(crate) hidden: bool,
    /// The rows of the body in preorder.
    pub(crate) rows: Vec<GridRow>,
}

/// One row of the grid. Every variant is boxed, so each row stays at 16 B (`clippy::large_enum_variant`).
pub(crate) enum GridRow {
    /// The row of a leaf or a row `[*]` with the limit inputs of all elements.
    Leaf(Box<LeafRow>),
    /// The row with the mode button of an array level.
    Mode(Box<ModeRow>),
    /// The row with the toggle button of a group.
    Toggle(Box<ToggleRow>),
}

impl GridRow {
    /// Return the leaf row, or `None` for another kind.
    pub(crate) fn leaf(&self) -> Option<&LeafRow> {
        match self {
            Self::Leaf(row) => Some(row.as_ref()),
            Self::Mode(_) | Self::Toggle(_) => None,
        }
    }

    /// Return the mode row, or `None` for another kind.
    pub(crate) fn mode(&self) -> Option<&ModeRow> {
        match self {
            Self::Mode(row) => Some(row.as_ref()),
            Self::Leaf(_) | Self::Toggle(_) => None,
        }
    }

    /// Return the toggle row, or `None` for another kind.
    pub(crate) fn toggle(&self) -> Option<&ToggleRow> {
        match self {
            Self::Toggle(row) => Some(row.as_ref()),
            Self::Leaf(_) | Self::Mode(_) => None,
        }
    }
}

/// The row of one leaf, or a row `[*]` that holds the limit of every element of a level.
pub(crate) struct LeafRow {
    /// The number of the row. The row header has the `id` `grid-row-<number>`.
    pub(crate) number: usize,
    /// The leaf path that the row header shows. It is empty for a primitive, whose header shows
    /// the root label of the view.
    pub(crate) path: String,
    /// The type of the leaf, for example `STRING(20)`.
    pub(crate) type_text: TypeText,
    /// The cell "every element" of a row `[*]`. Its `id` is `grid-row-<number>-all`. Its inputs name it in `aria-labelledby`.
    pub(crate) all: Option<AllCell>,
    /// The value input. A row `[*]` has none.
    pub(crate) value: Option<ValueCell>,
    /// The number `i` of the limit row of a row with limit inputs. The names of its inputs are
    /// `limits[i].<field>`. Its hidden field `limits[i].leaf_path` holds the shown path.
    pub(crate) limit_index: Option<usize>,
    /// The input of the minimum of a numeric or time leaf.
    pub(crate) min: Option<InputCell>,
    /// The input of the maximum of a numeric or time leaf.
    pub(crate) max: Option<InputCell>,
    /// The input of the maximum length of a string leaf.
    pub(crate) max_length: Option<InputCell>,
    /// The limit of the row `[*]` as text, for an element row of the mode "one limit for all".
    pub(crate) from_all: String,
}

impl LeafRow {
    /// Return the `id` of each input of the row.
    fn input_ids(&self) -> impl Iterator<Item = InputId> {
        let value = self.value.as_ref().map(|cell| cell.id);
        let limits = [&self.min, &self.max, &self.max_length]
            .into_iter()
            .filter_map(|cell| cell.as_ref().map(|cell| cell.id));
        value.into_iter().chain(limits)
    }
}

/// The cell "every element" of a row `[*]`. Its `id` is `grid-row-<number>-all`.
pub(crate) struct AllCell {
    /// The words "every element" with the index range of the level.
    pub(crate) text: String,
}

/// The value input of a leaf (ADR-0039 (a)).
pub(crate) struct ValueCell {
    /// The `id` `value-<n>`. `n` is the index of the leaf in preorder.
    pub(crate) id: InputId,
    /// The text of the input.
    pub(crate) text: String,
    /// True for a `BOOL` leaf. It shows a select with `true` and `false`.
    pub(crate) choice: bool,
    /// The length of a string type. Zero gives no attribute `maxlength`.
    pub(crate) maxlength: u16,
    /// The hint of the class of the leaf. `None` without a hint.
    pub(crate) hint: Option<HintId>,
}

/// One limit input of a row.
pub(crate) struct InputCell {
    /// The `id`, for example `limits-0-min`.
    pub(crate) id: InputId,
    /// The text of the input.
    pub(crate) text: String,
    /// The hint of the class of the leaf, for a bound. `None` for a maximum length.
    pub(crate) hint: Option<HintId>,
}

/// The row with the mode button of one type level (ADR-0039 (k), ADR-0223).
pub(crate) struct ModeRow {
    /// The fixed `id` of the button, for example `grid-mode-0`.
    pub(crate) id: String,
    /// The type level, for example `[*].arr[*]`. The button sends it as `limit_mode`.
    pub(crate) level: String,
    /// The label of the button.
    pub(crate) label: String,
    /// The sentence that names the current mode.
    pub(crate) current: String,
    /// The notice after a switch back with different element limits. Empty otherwise.
    pub(crate) notice: String,
}

/// The row with the toggle button of a group (ADR-0039 (l)).
pub(crate) struct ToggleRow {
    /// The `id` of the group that the button controls.
    pub(crate) group: String,
    /// True when the group is open.
    pub(crate) expanded: bool,
    /// The label: the index range and the level.
    pub(crate) text: String,
}

impl GridView {
    /// Build the grid of a tree in the language of `t` (design D8).
    pub(crate) fn build(source: GridSource<'_>, t: Texts<'_>) -> Self {
        #[cfg(test)]
        build_count::record();
        walk::build(source, t)
    }

    /// Return the `id` of one input of a leaf path, or `None` when the grid has no such input.
    ///
    /// `LeafInput::Value` gives the value input `value-<n>`. `LeafInput::Limit` gives the first
    /// limit input of the row that holds the limit of the path. In the mode "one limit for all
    /// elements", that row is the row `[*]`.
    pub(crate) fn input_id(&self, path: &LeafPath, input: LeafInput) -> Option<String> {
        let ids = self.ids.get(&path.to_string())?;
        match input {
            LeafInput::Value => ids.value,
            LeafInput::Limit => ids.limit,
            LeafInput::LimitMax => ids.limit_max,
            LeafInput::LimitMaxLength => ids.limit_max_length,
        }
        .map(|id| id.to_string())
    }

    /// Return the `id` of the input of a fault of a leaf, or `None` (design D9, ADR-0039 (n)).
    ///
    /// A fault of the value (`E-RCP-004`, `E-RCP-005`, `E-RCP-028`) names the value input. Any
    /// other fault of a leaf names the first limit input of its limit row.
    ///
    /// `E-RCP-055` names its part in `field`. The value gives the value input of the leaf. A leaf
    /// without a value input, such as the row `[*]`, gives its first limit input. The limit `min`
    /// gives the first limit input. The limit `max` gives the `max` input of the limit row.
    pub(crate) fn input_of(&self, error: &RecipeError) -> Option<String> {
        let path = leaf_of(error)?;
        if let RecipeError::PrecisionExceeded { field, .. } = error {
            return match field {
                PrecisionField::Value => self
                    .input_id(path, LeafInput::Value)
                    .or_else(|| self.input_id(path, LeafInput::Limit)),
                PrecisionField::LimitMin => self.input_id(path, LeafInput::Limit),
                PrecisionField::LimitMax => self
                    .input_id(path, LeafInput::LimitMax)
                    .or_else(|| self.input_id(path, LeafInput::Limit)),
            };
        }
        let input = match error {
            RecipeError::ValueOutOfLimit { .. }
            | RecipeError::ValueShapeMismatch { .. }
            | RecipeError::RebindNeedsValue { .. } => LeafInput::Value,
            _limit => LeafInput::Limit,
        };
        self.input_id(path, input)
    }

    /// Return the `id` of the input of a rule fault of a stored part, or `None` (ADR-0118, design D7).
    ///
    /// A value fault names the value input of its leaf. The limit `min` names the first limit
    /// input. The limit `max` names the `max` input. A leaf without that input gives its first
    /// limit input. The address has no leaf and no input in the grid.
    pub(crate) fn input_of_field(&self, field: &RuleField) -> Option<String> {
        let path = field_path(field)?;
        field_input(field, self.ids.get(&path.to_string())?).map(|id| id.to_string())
    }

    /// Return the `id` of each input that shows the part of a rule fault, in grid order (ADR-0118).
    ///
    /// A fault of a shared bound names the path `[*]`. The grid shows that bound in one row `[*]`,
    /// or in one limit row per element after the mode "one limit per element". In the second case
    /// the result holds the input of each element that the path covers.
    pub(crate) fn inputs_of_field(&self, field: &RuleField) -> Vec<String> {
        if let Some(id) = self.input_of_field(field) {
            return vec![id];
        }
        let Some(path) = field_path(field) else {
            return Vec::new();
        };
        let found: BTreeSet<(usize, String)> = self
            .ids
            .iter()
            .filter(|(key, _ids)| {
                LeafPath::parse(key).is_ok_and(|shown| covers(path.segments(), shown.segments()))
            })
            .filter_map(|(_key, ids)| field_input(field, ids))
            .map(|id| id.to_string())
            .map(|id| (id.len(), id))
            .collect();
        found.into_iter().map(|(_len, id)| id).collect()
    }

    /// Return the `id` of each maximum length input that the grid shows.
    pub(crate) fn max_length_ids(&self) -> impl Iterator<Item = InputId> {
        self.bodies
            .iter()
            .flat_map(|body| body.rows.iter())
            .filter_map(GridRow::leaf)
            .filter_map(|row| row.max_length.as_ref().map(|cell| cell.id))
    }

    /// Return the text of each input of the grid by the `id` of the input.
    ///
    /// A closed group is part of the result, because its inputs still submit.
    pub(crate) fn input_texts(&self) -> BTreeMap<String, &str> {
        self.bodies
            .iter()
            .flat_map(|body| body.rows.iter())
            .filter_map(GridRow::leaf)
            .flat_map(|row| {
                let value = row.value.as_ref().map(|cell| (cell.id, &cell.text));
                let limits = [&row.min, &row.max, &row.max_length]
                    .into_iter()
                    .filter_map(|cell| cell.as_ref().map(|cell| (cell.id, &cell.text)));
                value.into_iter().chain(limits)
            })
            .map(|(id, text)| (id.to_string(), text.as_str()))
            .collect()
    }

    /// Open each group that holds an input with an error line (ADR-0039 (l), ADR-0041 (e)).
    #[must_use]
    pub(crate) fn with_errors(self, errors: &FormErrors) -> Self {
        let open: BTreeSet<String> = self
            .bodies
            .iter()
            .filter(|body| !body.id.is_empty())
            .filter(|body| {
                body.rows
                    .iter()
                    .filter_map(GridRow::leaf)
                    .flat_map(LeafRow::input_ids)
                    .any(|id| !errors.lines(&id.to_string()).is_empty())
            })
            .map(|body| body.id.clone())
            .collect();
        let bodies = self
            .bodies
            .into_iter()
            .map(|body| GridBody {
                hidden: body.hidden && !open.contains(&body.id),
                rows: body
                    .rows
                    .into_iter()
                    .map(|row| opened(row, &open))
                    .collect(),
                id: body.id,
            })
            .collect();
        Self { bodies, ..self }
    }
}

/// The read-only grid of a value and its limits, the answer of `SetParameterValue` (design D7).
#[derive(Template)]
#[template(path = "grid-values.html")]
pub(crate) struct GridValuesFragment<'a> {
    /// The texts of the UI language.
    pub(crate) t: Texts<'a>,
    /// The grid. The fragment shows its texts and no input.
    pub(crate) view: &'a GridView,
}

/// The read-only rows of the limits, the answer of `GetLimits` and `ReplaceLimits` (design D7).
#[derive(Template)]
#[template(path = "grid-limits.html")]
pub(crate) struct GridLimitsFragment<'a> {
    /// The texts of the UI language.
    pub(crate) t: Texts<'a>,
    /// One row per limit row of the parameter. A row `[*]` holds the limit of every element.
    pub(crate) rows: &'a [LimitTexts],
    /// The text of the row with the empty leaf path: the tag of the parameter.
    pub(crate) root_label: String,
}

/// Return the leaf path of a rule field, or `None` for the address.
const fn field_path(field: &RuleField) -> Option<&LeafPath> {
    match field {
        RuleField::Value(path) | RuleField::LimitMin(path) | RuleField::LimitMax(path) => {
            Some(path)
        }
        RuleField::Address => None,
    }
}

/// Return the input of `ids` that shows the part `field`. A missing input gives the first limit input.
fn field_input(field: &RuleField, ids: &LeafIds) -> Option<InputId> {
    match field {
        RuleField::Value(_path) => ids.value.or(ids.limit),
        RuleField::LimitMin(_path) => ids.limit,
        RuleField::LimitMax(_path) => ids.limit_max.or(ids.limit),
        RuleField::Address => None,
    }
}

/// Return true when the fault path `fault` covers the shown path `shown`.
///
/// Both paths have the same segments. A segment `[*]` of the fault covers any index segment.
fn covers(fault: &[LeafSegment], shown: &[LeafSegment]) -> bool {
    fault.len() == shown.len()
        && fault.iter().zip(shown).all(|(wanted, found)| {
            wanted == found
                || (matches!(wanted, LeafSegment::All) && matches!(found, LeafSegment::Index(_)))
        })
}

/// Return the row with its toggle expanded when its group is in `open`.
fn opened(row: GridRow, open: &BTreeSet<String>) -> GridRow {
    match row {
        GridRow::Toggle(mut toggle) => {
            toggle.expanded = toggle.expanded || open.contains(&toggle.group);
            GridRow::Toggle(toggle)
        }
        other => other,
    }
}
