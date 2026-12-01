//! Read port of the recipe pages (design D5, ADR-0042, ADR-0043).

use std::collections::BTreeMap;

use async_trait::async_trait;
use recipe_domain::export::Sha256;
use recipe_domain::identity::Login;
use recipe_domain::plant::{MachineCode, PlcTypeId, S7Address, UnitId, UnitPath};
use recipe_domain::recipe::{
    LangCode, Ordinal, ParameterKey, ParameterTag, PlcSymbol, RecipeId, RecipeVersionId,
    ReferenceNumber, StoredParameter, StoredValue, VersionState,
};
use recipe_domain::text::{LongText, Text};
use recipe_domain::timestamp::Timestamp;

use crate::error::StorageError;

/// The list of exportable recipes lives in `recipe-domain`, so `recipe-export` can write it
/// without a dependency on `recipe-app`.
pub use recipe_domain::export::{ExportableRecipe, ExportableRecipes};

/// The filter of `RecipeReads::list_recipes`.
///
/// The type solves one problem: the recipe list has four independent choices, and a struct names
/// each choice at the call site.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecipeFilter {
    /// A text that the reference number or the name must contain, with no difference of case.
    /// `None` keeps every recipe.
    pub text: Option<Text>,
    /// The code of the live machine of the recipes. An archived machine with the same code keeps
    /// none of its recipes (A32). `None` keeps every machine.
    pub machine: Option<MachineCode>,
    /// A state that at least one version of the recipe must have. `None` keeps every recipe.
    pub status: Option<VersionState>,
    /// Whether the list also holds the deleted recipes.
    pub include_deleted: bool,
}

/// One row of the list of recipes.
///
/// The type solves one problem: the list page needs six columns of a recipe and not the whole
/// root with its version headers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeSummary {
    /// The reference number of the recipe.
    pub reference: ReferenceNumber,
    /// The name of the recipe.
    pub name: Text,
    /// The code of the machine of the recipe.
    pub machine_code: MachineCode,
    /// Whether the recipe is deleted.
    pub deleted: bool,
    /// The number of the approved version, or `None` when the recipe has none.
    pub approved: Option<u32>,
    /// The number of the live draft, or `None` when the recipe has none.
    pub draft: Option<u32>,
}

/// One row of the list of versions of a recipe.
///
/// The type solves one problem: the version table shows six columns and needs no parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionSummary {
    /// The number of the version in its recipe.
    pub number: u32,
    /// The state of the version.
    pub state: VersionState,
    /// The change note of the version.
    pub change_note: LongText,
    /// The instant when the version was created.
    pub created_at: Timestamp,
    /// The instant of the approval, or `None` for a version that was never approved.
    pub approved_at: Option<Timestamp>,
}

/// The header of one version with the logins of its actors.
///
/// The type solves one problem: the version page shows the actors by login, and a page must not
/// join the user table by itself. `row_version` and `updated_at` come from the same row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionDetail {
    /// The identifier of the version.
    pub id: RecipeVersionId,
    /// The recipe of the version.
    pub recipe: RecipeId,
    /// The number of the version in its recipe.
    pub number: u32,
    /// The state of the version.
    pub state: VersionState,
    /// The change note of the version.
    pub change_note: LongText,
    /// The hash that approval stored for an approved or retired version, or `None` for a draft
    /// (`api.md` §6).
    pub content_sha256: Option<Sha256>,
    /// The number of the base version of this version, or `None` for a version without a base.
    pub based_on: Option<u32>,
    /// The login of the user who created the version.
    pub created_by: Login,
    /// The login of the user who approved the version, or `None` for a version never approved.
    pub approved_by: Option<Login>,
    /// The instant when the version was created.
    pub created_at: Timestamp,
    /// The instant of the approval, or `None` for a version that was never approved.
    pub approved_at: Option<Timestamp>,
    /// The instant of the last change of the version row.
    pub updated_at: Timestamp,
    /// The `row_version` of the version row (ADR-0008).
    pub row_version: i64,
}

/// One row of the parameter table of a version.
///
/// The page read loads no value and no limit row. It loads at most one translation name for each
/// row, the name of the requested language (ADR-0012). A value can have 1 MiB.
/// `parameter_by_key` loads one parameter in full. `parameter_values` loads the values of the
/// every row of one page (ADR-0121).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParameterRow {
    /// The key of the parameter in a URL.
    pub key: ParameterKey,
    /// The unit that holds the parameter.
    pub unit: UnitId,
    /// The path of that unit.
    pub unit_path: UnitPath,
    /// The tag of the parameter.
    pub tag: ParameterTag,
    /// The English name of the parameter.
    pub name_en: Text,
    /// The name in the requested language, or `None` when the parameter has no translation in it
    /// or the page read asked for no language.
    pub translated_name: Option<Text>,
    /// The position of the parameter among the parameters of its unit.
    pub ordinal: Ordinal,
    /// The type of the parameter.
    pub plc_type: PlcTypeId,
    /// The S7 address of the parameter, or `None` on a platform without addresses.
    pub s7_address: Option<S7Address>,
    /// The PLC symbol of the parameter, or `None` when the parameter has no symbol.
    pub plc_symbol: Option<PlcSymbol>,
}

/// The count of the parameters of one unit in a version.
///
/// The type solves one problem: a draft with many parameters shows one unit per page, and the
/// page links to every unit with its count (`api.md` section 2.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitCount {
    /// The unit that holds the parameters.
    pub unit: UnitId,
    /// The path of that unit.
    pub path: UnitPath,
    /// The number of parameters of the version in that unit.
    pub count: u32,
}

/// Read port of the recipe pages.
///
/// The port solves one problem: the query use cases of the recipe pages read lists, headers, and
/// parameter rows without a lock and without the whole aggregate. Each method runs a fixed number
/// of statements that does not grow with the count of rows. A `RepeatableRead` transaction gives
/// all methods of one query the same snapshot (ADR-0042).
#[async_trait]
pub trait RecipeReads: Send {
    /// Read one page of the recipes without a lock (`/recipes`).
    ///
    /// A row matches `filter.text` when the reference number or the name contains the text with
    /// no difference of case. A row matches `filter.machine` when its machine is live and has that
    /// code. A row matches `filter.status` when one of its versions has that
    /// state. A deleted recipe matches only with `filter.include_deleted`. The rows come in the
    /// byte order of the reference number. The page starts after `offset` rows and holds at
    /// most `limit` rows.
    ///
    /// # Errors
    ///
    /// Returns `StorageError::Other` (`E-DB-008`) when `offset` is above `i64::MAX`.
    async fn list_recipes(
        &mut self,
        filter: &RecipeFilter,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<RecipeSummary>, StorageError>;

    /// Read one page of the versions of `recipe`, the newest number first.
    ///
    /// # Errors
    ///
    /// Returns `StorageError::Other` (`E-DB-008`) when `offset` is above `i64::MAX`.
    async fn version_page(
        &mut self,
        recipe: RecipeId,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<VersionSummary>, StorageError>;

    /// Read the header of `version` with the logins of its actors.
    ///
    /// A missing version gives `None`.
    async fn version_detail(
        &mut self,
        version: RecipeVersionId,
    ) -> Result<Option<VersionDetail>, StorageError>;

    /// Read the login of the actor of the last change of `recipe` at the instant `at`.
    ///
    /// `at` is `updated_at` of the version row (ADR-0043 (m)). The method matches `at` with the
    /// commit time of the audit entries of the recipe. A time without an entry, or an entry
    /// without an actor, gives `None`. Two entries at one instant give the entry that was written last.
    async fn last_change(
        &mut self,
        recipe: RecipeId,
        at: Timestamp,
    ) -> Result<Option<Login>, StorageError>;

    /// Read one page of the parameters of `version`.
    ///
    /// `unit` keeps the parameters of one unit. `lang` names the language of the translated name
    /// of each row. The tag must equal the stored tag (ADR-0126 (a)). `None` reads no translation.
    /// The rows come in the order of the unit path by
    /// its numbers (`U1.2` before `U1.10`), the ordinal, and the tag. The page starts after `offset` rows and holds at most
    /// `limit` rows.
    ///
    /// # Errors
    ///
    /// Returns `StorageError::Other` (`E-DB-008`) when `offset` is above `i64::MAX`.
    async fn parameter_page(
        &mut self,
        version: RecipeVersionId,
        unit: Option<UnitId>,
        lang: Option<&LangCode>,
        offset: u64,
        limit: u32,
    ) -> Result<Vec<ParameterRow>, StorageError>;

    /// Read the stored value of each parameter of `version` whose key is in `keys`.
    ///
    /// The caller passes the keys of every row of one page, also the array and the struct rows.
    /// The read check runs the address rules for every row (ADR-0118, ADR-0121 (a)). A key that
    /// `version` does not hold gives no entry. `keys` holds at most `page.parameters` keys.
    /// One call reads at most `page.parameters` rows times `budget.value_bytes` bytes of values
    /// (ADR-0121 (f), `reliability.md` section 7.11). The method reads no limit row and no
    /// translation row.
    async fn parameter_values(
        &mut self,
        version: RecipeVersionId,
        keys: &[ParameterKey],
    ) -> Result<BTreeMap<ParameterKey, StoredValue>, StorageError>;

    /// Count the parameters of `version` in each unit that holds one.
    ///
    /// The rows come in the order of the unit path by its numbers (`U1.2` before `U1.10`).
    async fn unit_counts(
        &mut self,
        version: RecipeVersionId,
    ) -> Result<Vec<UnitCount>, StorageError>;

    /// Read the parameter with `key` in `version`, with its limits and its translations.
    ///
    /// A missing parameter gives `None`.
    async fn parameter_by_key(
        &mut self,
        version: RecipeVersionId,
        key: ParameterKey,
    ) -> Result<Option<StoredParameter>, StorageError>;

    /// Read the recipes of the machine `machine` that have an `Approved` version.
    ///
    /// The method resolves the machine by ADR-0109 (j): the live machine with the code, else the
    /// machine with that code that has the latest `archived_at`. A deleted recipe does not
    /// appear. The rows come in the byte order of the reference number, each with the hash that
    /// approval stored. A code that names no machine gives `None`.
    async fn exportable_recipes(
        &mut self,
        machine: MachineCode,
    ) -> Result<Option<ExportableRecipes>, StorageError>;
}
