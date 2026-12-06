//! The table of the XSS corpus coverage: the cover of each field of a request struct.

/// Why a field carries no free text. The comparison checks each kind against the source.
#[derive(Clone, Copy, Debug)]
pub(super) enum Kind {
    /// The Rust name starts with `_`, so no handler reads the field.
    Unread,
    /// The type is an integer type or `bool`, also inside `Option`.
    Typed,
    /// The type is `SecretField`, also inside `Option`.
    Secret,
    /// The function that turns the `String` into a value that is not text. The module of the
    /// struct reads the field next to a call of this path.
    Parsed(&'static str),
}

/// What covers one field of a request struct.
#[derive(Clone, Copy, Debug)]
pub(super) enum Cover {
    /// The name of the corpus test that sends the payloads through the field.
    Corpus(&'static str),
    /// The names of the corpus tests of a field that has more than one mode. Each test sends the
    /// payloads through the field.
    Corpora(&'static [&'static str]),
    /// The kind that shows the field carries no free text.
    NoText(Kind),
}

/// One entry of the table: the file below `src/`, the struct, the wire name, and the cover.
pub(super) type Entry = (&'static str, &'static str, &'static str, Cover);

const CSRF: Cover = Cover::NoText(Kind::Unread);
const TYPED: Cover = Cover::NoText(Kind::Typed);
const LANG: Cover = Cover::NoText(Kind::Parsed("Lang::parse"));
const ROLE: Cover = Cover::NoText(Kind::Parsed("Role::parse"));
const PAGE: Cover = Cover::NoText(Kind::Parsed("path_values::page"));
const FORM_STRING_ENCODING: Cover = Cover::NoText(Kind::Parsed("StringEncoding::parse"));
const COMMAND_STRING_ENCODING: Cover = Cover::NoText(Kind::Parsed("parse_encoding"));
const FILTERS: Cover =
    Cover::Corpus("approval_xss_filter_values_that_no_payload_can_satisfy_give_e_web_008");
const PLANT_GETS: Cover =
    Cover::Corpus("plant_xss_query_values_and_path_values_of_get_pages_give_their_error_code");
const RECIPE_GETS: Cover =
    Cover::Corpus("recipe_xss_query_values_of_get_pages_give_their_error_code");
const RECIPE_REFUSED: Cover =
    Cover::Corpus("recipe_xss_fields_that_the_server_refuses_give_their_error_code");
const RECIPE_TEXTS: Cover =
    Cover::Corpus("recipe_xss_text_fields_accept_a_valid_text_and_refuse_a_control_character");
const PLANT_REFUSED: Cover =
    Cover::Corpus("plant_xss_machine_fields_that_the_server_refuses_give_their_error_code");
const PLANT_MACHINE_NAMES: Cover =
    Cover::Corpus("plant_xss_machine_names_are_stored_and_shown_escaped");
const PLANT_RENAME: Cover =
    Cover::Corpus("plant_xss_rename_name_is_shown_escaped_in_the_answer_and_on_the_page");
const PLANT_DATA_BLOCK: Cover = Cover::Corpus(
    "plant_xss_data_block_number_payloads_give_their_error_code_and_show_escaped_in_the_form",
);
const PLANT_UNIT_REFUSED: Cover =
    Cover::Corpus("plant_xss_unit_fields_that_the_server_refuses_give_their_error_code");

const PLC_ROW_VERSION: Cover = Cover::NoText(Kind::Parsed("parse::<i64>"));
const MACHINE_ID_FIELD: Cover = Cover::NoText(Kind::Parsed("machine_id_field"));
const MACHINE_ID_QUERY: Cover = Cover::NoText(Kind::Parsed("machine_query"));
const PLC_RACK: Cover = Cover::NoText(Kind::Parsed("Rack::parse"));
const PLC_SLOT: Cover = Cover::NoText(Kind::Parsed("Slot::parse"));
const PLC_PORT: Cover = Cover::NoText(Kind::Parsed("TcpPort::parse"));
const PLC_COMM_MODE: Cover = Cover::NoText(Kind::Parsed("CommMode::parse"));
const PLC_HOST_TEXT: Cover =
    Cover::Corpus("connection_xss_host_payloads_are_refused_and_shown_escaped_in_the_form");
const PLC_FREE_TEXT: Cover =
    Cover::Corpus("connection_xss_address_and_login_are_stored_and_shown_escaped_on_both_pages");
/// The address of the mode `OpcUa` is free text. The address of the mode `RestApi` has its own
/// grammar and its own refusal, so it has its own corpus test (task 8.5 of `plc-comm-driver`).
const PLC_ADDRESS_TEXT: Cover = Cover::Corpora(&[
    "connection_xss_address_and_login_are_stored_and_shown_escaped_on_both_pages",
    "connection_xss_rest_api_address_payloads_are_refused_and_never_shown_again",
]);
const PLC_SECRET: Cover = Cover::NoText(Kind::Secret);
const ADAPTER_REPORT_FIELDS: Cover =
    Cover::Corpus("adapter_reports_xss_corpus_in_each_field_gives_422_without_echo");
const ADAPTER_RESULT_FIELDS: Cover =
    Cover::Corpus("adapter_result_xss_corpus_and_a_secret_in_an_extra_field_give_422_without_echo");

/// Each field of each `Deserialize` struct of `src/`, with the test or the reason that covers it.
pub(super) const TABLE: &[Entry] = &[
    ("lang.rs", "LangForm", "lang", LANG),
    (
        "pages/export_api/connection.rs",
        "ConnectionQuery",
        "recipe",
        Cover::NoText(Kind::Parsed("reference")),
    ),
    (
        "lang.rs",
        "LangForm",
        "next",
        Cover::Corpus("xss_corpus_next_field_of_post_lang_is_escaped"),
    ),
    ("lang.rs", "LangForm", "csrf_pre", CSRF),
    ("lang.rs", "LangForm", "csrf_token", CSRF),
    ("pages/diff.rs", "DiffQuery", "kind", FILTERS),
    ("pages/diff.rs", "DiffQuery", "page", FILTERS),
    ("pages/history.rs", "HistoryQuery", "before", FILTERS),
    (
        "pages/own.rs",
        "LoginFields",
        "login",
        Cover::Corpus("xss_corpus_login_field_of_post_login_is_escaped"),
    ),
    (
        "pages/own.rs",
        "LoginFields",
        "password",
        Cover::Corpus("xss_corpus_password_field_of_post_login_is_escaped"),
    ),
    ("pages/own.rs", "LoginFields", "csrf_pre", CSRF),
    ("pages/own.rs", "LoginFields", "csrf_token", CSRF),
    (
        "pages/own.rs",
        "PasswordFields",
        "current_password",
        Cover::Corpus("xss_corpus_current_password_field_of_post_me_password_is_escaped"),
    ),
    (
        "pages/own.rs",
        "PasswordFields",
        "password",
        Cover::Corpus("xss_corpus_password_field_of_post_me_password_is_escaped"),
    ),
    ("pages/own.rs", "PasswordFields", "csrf_token", CSRF),
    ("pages/security_events.rs", "EventsQuery", "kind", FILTERS),
    (
        "pages/security_events.rs",
        "EventsQuery",
        "login",
        Cover::Corpus(
            "approval_xss_login_filter_of_the_security_events_is_echoed_escaped_or_refused",
        ),
    ),
    (
        "pages/security_events.rs",
        "EventsQuery",
        "client_ip",
        FILTERS,
    ),
    ("pages/security_events.rs", "EventsQuery", "from", FILTERS),
    ("pages/security_events.rs", "EventsQuery", "to", FILTERS),
    ("pages/security_events.rs", "EventsQuery", "before", FILTERS),
    (
        "pages/users.rs",
        "CreateFields",
        "login",
        Cover::Corpus("xss_corpus_login_field_of_post_users_is_escaped"),
    ),
    ("pages/users.rs", "CreateFields", "role", ROLE),
    ("pages/users.rs", "CreateFields", "csrf_token", CSRF),
    ("pages/users.rs", "RoleFields", "role", ROLE),
    ("pages/users.rs", "RoleFields", "csrf_token", CSRF),
    ("pages/form_fields.rs", "TokenFields", "csrf_token", CSRF),
    (
        "pages/form_fields.rs",
        "MachineTokenFields",
        "csrf_token",
        CSRF,
    ),
    (
        "pages/form_fields.rs",
        "MachineTokenFields",
        "machine_id",
        MACHINE_ID_FIELD,
    ),
    (
        "pages/approval/approve.rs",
        "ApproveFields",
        "row_version",
        TYPED,
    ),
    (
        "pages/approval/approve.rs",
        "ApproveFields",
        "allow_outdated",
        TYPED,
    ),
    (
        "pages/approval/approve.rs",
        "ApproveFields",
        "csrf_token",
        CSRF,
    ),
    ("pages/approval/preview.rs", "PreviewQuery", "kind", FILTERS),
    ("pages/approval/preview.rs", "PreviewQuery", "page", FILTERS),
    ("pages/approval/preview.rs", "PreviewQuery", "rv", FILTERS),
    ("pages/audit/list.rs", "AuditQuery", "aggregate", FILTERS),
    ("pages/audit/list.rs", "AuditQuery", "entity_type", FILTERS),
    ("pages/audit/list.rs", "AuditQuery", "entity_id", FILTERS),
    ("pages/audit/list.rs", "AuditQuery", "actor", FILTERS),
    ("pages/audit/list.rs", "AuditQuery", "action", FILTERS),
    ("pages/audit/list.rs", "AuditQuery", "from", FILTERS),
    ("pages/audit/list.rs", "AuditQuery", "to", FILTERS),
    ("pages/audit/list.rs", "AuditQuery", "before", FILTERS),
    (
        "pages/machines/commands.rs",
        "NameFields",
        "name",
        PLANT_RENAME,
    ),
    (
        "pages/machines/commands.rs",
        "NameFields",
        "machine_id",
        MACHINE_ID_FIELD,
    ),
    (
        "pages/machines/commands.rs",
        "NameFields",
        "csrf_token",
        CSRF,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "row_version",
        PLC_ROW_VERSION,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "machine_id",
        MACHINE_ID_FIELD,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "host",
        PLC_HOST_TEXT,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "rack",
        PLC_RACK,
    ),
    (
        "pages/machines/data_block_commands.rs",
        "DataBlockFields",
        "db_number",
        PLANT_DATA_BLOCK,
    ),
    (
        "pages/machines/data_block_commands.rs",
        "DataBlockFields",
        "machine_id",
        MACHINE_ID_FIELD,
    ),
    (
        "pages/machines/data_block_commands.rs",
        "DataBlockFields",
        "csrf_token",
        CSRF,
    ),
    (
        "pages/machines/string_encoding_commands.rs",
        "StringEncodingFields",
        "string_encoding",
        COMMAND_STRING_ENCODING,
    ),
    (
        "pages/machines/string_encoding_commands.rs",
        "StringEncodingFields",
        "machine_id",
        MACHINE_ID_FIELD,
    ),
    (
        "pages/machines/string_encoding_commands.rs",
        "StringEncodingFields",
        "csrf_token",
        CSRF,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "slot",
        PLC_SLOT,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "port",
        PLC_PORT,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "address",
        PLC_ADDRESS_TEXT,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "comm_mode",
        PLC_COMM_MODE,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "login",
        PLC_FREE_TEXT,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "password",
        PLC_SECRET,
    ),
    (
        "pages/machines/connection_request.rs",
        "ConnectionRequest",
        "csrf_token",
        CSRF,
    ),
    (
        "pages/machines/form.rs",
        "CreateFields",
        "code",
        PLANT_REFUSED,
    ),
    (
        "pages/machines/form.rs",
        "CreateFields",
        "name",
        PLANT_MACHINE_NAMES,
    ),
    (
        "pages/machines/form.rs",
        "CreateFields",
        "plc_platform",
        PLANT_REFUSED,
    ),
    (
        "pages/machines/form.rs",
        "CreateFields",
        "db_number",
        PLANT_REFUSED,
    ),
    (
        "pages/machines/form.rs",
        "CreateFields",
        "string_encoding",
        FORM_STRING_ENCODING,
    ),
    (
        "pages/machines/form.rs",
        "CreateFields",
        "main_unit_name",
        PLANT_MACHINE_NAMES,
    ),
    ("pages/machines/form.rs", "CreateFields", "csrf_token", CSRF),
    (
        "pages/machines/list.rs",
        "ListQuery",
        "q",
        Cover::Corpus("plant_xss_search_text_of_the_machine_list_is_echoed_escaped"),
    ),
    ("pages/machines/list.rs", "ListQuery", "page", PLANT_GETS),
    (
        "pages/machines/list.rs",
        "ListQuery",
        "show_archived",
        PLANT_GETS,
    ),
    (
        "pages/machines/list.rs",
        "ListQuery",
        "archived",
        PLANT_GETS,
    ),
    (
        "pages/machines/page.rs",
        "CodeQuery",
        "archived",
        PLANT_GETS,
    ),
    // The plain keys of the pair readers of the parameter forms. No struct names them (`key_lists`).
    (
        "pages/parameters/fields.rs",
        "COMMON_KEYS",
        "row_version",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "unit_path",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "tag",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "name_en",
        RECIPE_TEXTS,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "description_en",
        RECIPE_TEXTS,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "type",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "s7_address",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "plc_symbol",
        RECIPE_TEXTS,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "ordinal",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "value_type",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "fields",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "PARAMETER_KEYS",
        "limit_mode",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "REBIND_KEYS",
        "from_type_id",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/fields.rs",
        "REBIND_KEYS",
        "to_type_id",
        RECIPE_REFUSED,
    ),
    ("pages/parameters/new.rs", "NewQuery", "unit", RECIPE_GETS),
    (
        "pages/parameters/table.rs",
        "TableQuery",
        "unit",
        RECIPE_GETS,
    ),
    (
        "pages/parameters/table.rs",
        "TableQuery",
        "page",
        RECIPE_GETS,
    ),
    (
        "pages/parameters/translation_routes.rs",
        "TranslationFields",
        "row_version",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/translation_routes.rs",
        "TranslationFields",
        "name",
        RECIPE_TEXTS,
    ),
    (
        "pages/parameters/translation_routes.rs",
        "TranslationFields",
        "description",
        RECIPE_TEXTS,
    ),
    (
        "pages/parameters/translation_routes.rs",
        "TranslationFields",
        "csrf_token",
        CSRF,
    ),
    (
        "pages/parameters/translation_routes.rs",
        "RowFields",
        "row_version",
        RECIPE_REFUSED,
    ),
    (
        "pages/parameters/translation_routes.rs",
        "RowFields",
        "csrf_token",
        CSRF,
    ),
    (
        "pages/recipes/form.rs",
        "CreateFields",
        "machine_id",
        RECIPE_REFUSED,
    ),
    (
        "pages/recipes/form.rs",
        "CreateFields",
        "reference_number",
        RECIPE_REFUSED,
    ),
    (
        "pages/recipes/form.rs",
        "CreateFields",
        "name",
        RECIPE_TEXTS,
    ),
    (
        "pages/recipes/form.rs",
        "CreateFields",
        "change_note",
        RECIPE_TEXTS,
    ),
    ("pages/recipes/form.rs", "CreateFields", "csrf_token", CSRF),
    (
        "pages/recipes/list.rs",
        "ListQuery",
        "q",
        Cover::Corpus("recipe_xss_search_text_of_the_recipe_list_is_echoed_escaped"),
    ),
    ("pages/recipes/list.rs", "ListQuery", "machine", RECIPE_GETS),
    ("pages/recipes/list.rs", "ListQuery", "status", RECIPE_GETS),
    ("pages/recipes/list.rs", "ListQuery", "page", RECIPE_GETS),
    (
        "pages/recipes/list.rs",
        "ListQuery",
        "show_deleted",
        RECIPE_GETS,
    ),
    ("pages/recipes/page.rs", "PageQuery", "page", RECIPE_GETS),
    (
        "pages/recipes/rename.rs",
        "NameFields",
        "name",
        RECIPE_TEXTS,
    ),
    ("pages/recipes/rename.rs", "NameFields", "csrf_token", CSRF),
    ("pages/types/form.rs", "FormQuery", "from", PLANT_GETS),
    (
        "pages/types/form.rs",
        "FormQuery",
        "machine_id",
        MACHINE_ID_QUERY,
    ),
    ("pages/types/tree.rs", "TypeQuery", "rev", PLANT_GETS),
    ("pages/types/usage.rs", "UsageQuery", "rev", PLANT_GETS),
    ("pages/types/usage.rs", "UsageQuery", "page", PLANT_GETS),
    (
        "pages/units/add.rs",
        "AddFields",
        "parent_path",
        PLANT_UNIT_REFUSED,
    ),
    (
        "pages/units/add.rs",
        "AddFields",
        "segment",
        PLANT_UNIT_REFUSED,
    ),
    (
        "pages/units/add.rs",
        "AddFields",
        "name",
        Cover::Corpus("plant_xss_unit_name_is_shown_escaped_in_the_new_tree"),
    ),
    (
        "pages/units/add.rs",
        "AddFields",
        "machine_id",
        MACHINE_ID_FIELD,
    ),
    ("pages/units/add.rs", "AddFields", "csrf_token", CSRF),
    (
        "pages/units/commands.rs",
        "NameFields",
        "name",
        PLANT_RENAME,
    ),
    (
        "pages/units/commands.rs",
        "NameFields",
        "machine_id",
        MACHINE_ID_FIELD,
    ),
    ("pages/units/commands.rs", "NameFields", "csrf_token", CSRF),
    ("pages/units/form.rs", "NewQuery", "parent_path", PLANT_GETS),
    (
        "pages/units/form.rs",
        "NewQuery",
        "machine_id",
        MACHINE_ID_QUERY,
    ),
    (
        "pages/machines/connection.rs",
        "EditQuery",
        "machine_id",
        MACHINE_ID_QUERY,
    ),
    (
        "pages/users/query.rs",
        "ListQuery",
        "q",
        Cover::Corpus("xss_corpus_search_field_of_get_users_is_escaped"),
    ),
    ("pages/users/query.rs", "ListQuery", "page", PAGE),
    (
        "pages/versions/actions.rs",
        "VersionedFields",
        "row_version",
        TYPED,
    ),
    (
        "pages/versions/actions.rs",
        "VersionedFields",
        "csrf_token",
        CSRF,
    ),
    (
        "pages/versions/compare.rs",
        "CompareQuery",
        "n",
        RECIPE_GETS,
    ),
    (
        "pages/versions/compare.rs",
        "CompareQuery",
        "m",
        RECIPE_GETS,
    ),
    (
        "pages/versions/form.rs",
        "CreateFields",
        "based_on",
        RECIPE_REFUSED,
    ),
    (
        "pages/versions/form.rs",
        "CreateFields",
        "change_note",
        RECIPE_TEXTS,
    ),
    ("pages/versions/form.rs", "CreateFields", "csrf_token", CSRF),
    (
        "pages/versions/load.rs",
        "LoadFields",
        "load_request_id",
        RECIPE_REFUSED,
    ),
    ("pages/versions/load.rs", "LoadFields", "csrf_token", CSRF),
    (
        "pages/versions/page.rs",
        "VersionQuery",
        "unit",
        RECIPE_GETS,
    ),
    (
        "pages/versions/page.rs",
        "VersionQuery",
        "page",
        RECIPE_GETS,
    ),
    (
        "adapter/reports.rs",
        "ReportBody",
        "run_id",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "ReportBody",
        "seq",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "ReportBody",
        "machines",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "EntryBody",
        "code",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "EntryBody",
        "state",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "EntryBody",
        "loaded",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "EntryBody",
        "claim",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "LoadedBody",
        "reference_number",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "LoadedBody",
        "version",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/reports.rs",
        "LoadedBody",
        "content_sha256",
        ADAPTER_REPORT_FIELDS,
    ),
    (
        "adapter/result.rs",
        "RawResult",
        "outcome",
        ADAPTER_RESULT_FIELDS,
    ),
    (
        "adapter/result.rs",
        "RawResult",
        "content_sha256",
        ADAPTER_RESULT_FIELDS,
    ),
    (
        "adapter/result.rs",
        "RawResult",
        "reason",
        ADAPTER_RESULT_FIELDS,
    ),
    (
        "adapter/result.rs",
        "RawResult",
        "written",
        ADAPTER_RESULT_FIELDS,
    ),
    (
        "adapter/result.rs",
        "RawResult",
        "vendor_code",
        ADAPTER_RESULT_FIELDS,
    ),
];
