# Web rules

Source: `docs/architecture/api.md` §1 to §10, ADR-0001, ADR-0008, ADR-0015, ADR-0227. Load the skill `htmx:htmx` before you write templates.

## Rendering (api.md §1, ADR-0001)

- `recipe-web` renders HTML on the server with axum, askama, and HTMX 2. There is no JavaScript build chain.
- A full page request gets `text/html`. An HTMX request (`HX-Request: true`) gets a fragment.
- Only the export routes under `/export/` and the adapter routes under `/adapter/v1/` return JSON (ADR-0227).
- A path value parses into its value object. A bad path value never gives a 500. §1 gives the code of each bad value.
- Every mutating route accepts only `application/x-www-form-urlencoded`. The adapter routes under `/adapter/v1/` accept only `application/json` (section "Adapter routes"). Request structs use `#[serde(deny_unknown_fields)]`.
- Every mutating route uses `POST`. No route uses `PUT` or `DELETE` (ADR-0040).
- A parameter value travels as one field per leaf: `value` and the leaf path. A reader of pairs rejects an unknown key (ADR-0039).
- A form answer lists every bad field at once. It puts the summary into `#error-panel` and swaps the form out of band with a line under each field (ADR-0041). A changed form body (an unknown, malformed, or repeated key, or a `[*]` segment) gives one `E-WEB-008` line and no out-of-band form (ADR-0138). The login form keeps one line per answer (ADR-0132).
- UI text comes from the `fluent` bundles `pl` (default) and `en`. The cookie `recipe_lang` holds the choice (api.md §8).

## HTMX configuration (api.md §9)

The `<meta name="htmx-config">` tag sets these values:

- `allowEval: false`, `allowScriptTags: false`, `selfRequestsOnly: true`, `historyCacheSize: 0`.
- `timeout: 45000`. This is `htmx.request_timeout` in milliseconds (ADR-0158).
- `methodsThatUseUrlParams: ["get"]`. Then `hx-delete` sends a form body like `hx-post`.
- `includeIndicatorStyles: false`. The rules for `.htmx-indicator` are in `static/app.css`.
- `responseHandling: [{"code":"204","swap":false},{"code":"[23]..","swap":true},{"code":"[45]..","swap":true,"error":true},{"code":"...","swap":false}]`.
- Without that `responseHandling`, HTMX 2 does not swap `conflict.html`, `field-errors.html`, or `error.html`.
- `<body>` has `hx-history="false"` and `hx-headers` with the header `X-CSRF-Token`.
- Every approve form and save form has `hx-sync="closest form:drop"`. The retire, discard, delete, and restore forms have it too (ADR-0049). The create form `user-new-form` has it too (ADR-0172 (e)). The load, cancel, and release forms have it too (ADR-0227 (bj), (bl)).
- The approve, retire, discard, delete, restore, load, cancel, and release forms have no `hx-disabled-elt`, so the focus stays on the button (ADR-0049 (j), ADR-0227).
- The cancel and release forms also have `hx-push-url="false"`. Without it, a boosted success pushes the form URL, and the poll then requests that URL (ADR-0227 (bl)).

## CSP and scripts (api.md §9)

Every response sends this `Content-Security-Policy`:

```text
default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'
```

- Only four scripts exist: `static/htmx.min.js` (vendored HTMX 2, unchanged), `static/row-version.js` (at most 20 lines), `static/tree.js` (at most 50 lines), `static/request-state.js` (at most 45 lines, ADR-0227 (bi)).
- Do not add a script, an inline script, an inline style, or an inline event handler.
- User data never appears in an `hx-*` attribute or in a `<script>` tag.
- A URL with user data goes into a form `action` or a link `href` with `hx-boost="true"`. Each `hx-*` attribute of a page template holds a literal (ADR-0037).
- The export link of the version page is the exception. It has the literal `hx-boost="false"` and no boosted ancestor, because its answer is a file (ADR-0052 (c)).
- The one exception is `hx-headers` on `<body>` in `base.html`. It holds the CSRF token of the session (api.md §7.3).
- The poll of the machine page comes from no form and no link (ADR-0037). Its `hx-get=""` requests `location.href`. Its `hx-*` attributes still hold only literals (ADR-0227 (bf)).
- No URL holds the CSRF token. A form that sends `csrf_token` never sends a `GET` request.
- Never apply the askama filter `|safe` to a value that is not a literal.
- The style rules live in `static/app.css` and `static/components.css`. `design-system.md` section 1 says which rule goes into which file.

## Requests, concurrency, errors (api.md §4, §5, §7)

- Every mutating request (every method except `GET`, `HEAD`, and `OPTIONS`) carries the CSRF token: the field `csrf_token` or the header `X-CSRF-Token`. Only the adapter routes are exempt (section "Adapter routes").
- `POST /login` and `POST /lang` without a session use the pre-session token `csrf_pre`. A bad token gives `403 E-WEB-007`.
- A mutating request needs a matching `Origin` header or `Sec-Fetch-Site: same-origin`. A rejection writes a `csrf_rejected` security event. Only the adapter routes are exempt (section "Adapter routes").
- A guard on `/export/` and on `/adapter/v1/` refuses a `Sec-Fetch-Site` other than `same-origin` or `none`, and `HX-Request: true`. It gives `403 E-WEB-007` as JSON and a `csrf_rejected` event (ADR-0055, ADR-0227 (l)).
- Every form that mutates the version has the hidden field `row_version` (`api.md` §4 step 1). Every mutating request on a draft sends it.
- A success sets `HX-Trigger: {"rowVersion": <new>}`. A mismatch gives `409 E-WEB-001` with `conflict.html`.
- Every error fragment shows its code `E-<CTX>-<nnn>`, one sentence in the UI language, and the `request_id`. The fragment of `E-WEB-015` (a lost answer: the server renders its template and `request-state.js` copies it into `#error-panel`) has no `request_id` (ADR-0158).
- An HTMX error response sets `HX-Retarget: #error-panel` and `HX-Reswap: innerHTML show:#error-panel:top` (ADR-0036). It also sets `HX-Push-Url: false` (ADR-0037 (z)).
- The backstop `CatchPanicLayer` is the one exception to the two rules above and to the JSON answers of `/export/` and `/adapter/v1/`. It answers a plain `text/plain` `500` with `X-Request-Id`. The body holds the code `E-WEB-010` and the English text of its row in `reliability.md` section 1.2 without the reference. It sets no `HX-*` header (ADR-0057 (d), (e), api.md §5.1). Its other security headers come only from the defaults of Caddy (ADR-0057 (j)).
- Tokens, components, icons, and touch targets come from `docs/architecture/design-system.md`. No page shows a state by color alone.
- Only `E-WEB-004` (no session or expired session) uses `HX-Redirect: /login` (api.md §5.1).
- A session with `must_change_password` gets `303` to `/me/password` on every other route (`E-IDN-007`, api.md §7.4). A passive request gets `204` with `HX-Redirect: /me/password` instead (ADR-0228). `GET /static/*`, `GET /login`, and `POST /login` are outside this gate (ADR-0134).
- A response never shows `Debug` output, a stack trace, an SQL fragment, or a file path.
- The HTTP test suite sends an XSS payload corpus through every text field.

## Adapter routes (api.md §10, ADR-0227)

- Three `POST` routes serve the adapter: `/adapter/v1/reports`, `/adapter/v1/load-requests/{request_id}/claim`, and `/adapter/v1/load-requests/{request_id}/result`.
- Each adapter route has the route class `Access::Adapter(Operation)`. The session layer reads no cookie on such a route.
- The CSRF layer and the `Origin` check skip each route of the class `Access::Adapter`. They select the route by its class and never compare the path text.
- A test lists every route and proves that each person route still needs the CSRF token. It also sends `POST /adapter/v1/../users/mhoffman/deactivate` and its encoded forms.
- The Basic check of `api.md` §7.7 authenticates an adapter route with a permit of `adapter.basic_permits`. A `401` has `WWW-Authenticate: RecipeAdapter realm="adapter"`.
- The body is `application/json`, with no parameter or with `charset=utf-8`. The request structs use `#[serde(deny_unknown_fields)]`.
- A bad media type, JSON syntax, field, or value gives `422 E-LNK-009`. The field `path` names a path of the schema, never a key that the client sent.
- Every answer is JSON, also the answers of the timeout and of the read-only gate. Only the backstop panic layer keeps its `text/plain` answer (ADR-0057).
- The JSON error body holds `code`, `message`, and `request_id`. Only `E-LNK-009` adds `path`. `message` uses the default language `pl`, because the route reads no cookie.
- An answer of an adapter route sets no `HX-*` header.
- A malformed or unknown `{request_id}` gives `404 E-LNK-004` on an adapter route. On a UI route, it gives `404 E-WEB-005`.

## Read-only mode of the machine link (A24, ADR-0227 (ay))

- `ReportMachineState`, `ReportLoadResult`, and `GetMachineLink` apply in read-only mode. `ReportLoadResult` writes its audit entry.
- The gate layer refuses `ClaimLoadRequest` with `503 E-WEB-006` before the Basic check. The claim thus runs no hash and writes nothing.
- `RequestRecipeLoad`, `CancelRecipeLoad`, and `ReleaseRecipeLoad` give `503 E-WEB-006`. The page shows the read-only banner and no load, cancel, or release form.
- Under `/adapter/v1/`, the answer of `E-WEB-006` is the JSON error body.

## Passive poll of the machine page (api.md §7.2, §9, ADR-0227 (be) to (bi))

- The status part `#machine-link-panel` polls the server. It has the literal attributes `hx-get=""`, `hx-trigger="every 5s"`, `hx-target="this"`, `hx-swap="outerHTML"`, `hx-include="find input"`, and `data-passive`.
- The status part holds the hidden input `machine_id`, so the poll sends `machine_id` as a query key. No `hx-*` attribute holds user data.
- A template test requires that `every 5s` equals `ui.link_poll_interval` of `reliability.md` §7.11.
- The action part `#machine-link-actions` holds the cancel and release forms. It is outside the polled element, so each form and its focus stay after a poll.
- A passive request is a `GET` of `/machines/{code}` or `/machines/by-id/{uuid}` with `HX-Request: true` and `HX-Target: machine-link-panel`. Any other request with these headers is a normal request.
- The session layer checks a passive request with the passive session statement of `data-model.md` §3.6. That statement moves neither `last_seen_at` nor `expires_at`.
- An archived or missing machine gives `200` with a terminal status part. A missing, malformed, or other `machine_id` gives the same answer.
- The terminal status part has no `hx-get` and no `hx-trigger`, so its swap ends the poll.
- A passive request that fails in the error layer gives `204`. A panic that the inner panic layer catches also gives `204` to a passive request. `E-WEB-004` keeps `HX-Redirect: /login`. `E-IDN-007` gets `HX-Redirect: /me/password` (ADR-0228).
- `request-state.js` reads `event.detail.elt`, not `event.detail.target`. HTMX applies `HX-Retarget` to the target before `htmx:beforeSwap`.
- `event.detail.elt` equals the requesting element only because the status part has `hx-target="this"`. A change of that attribute needs `event.detail.requestConfig.elt`.
- In `htmx:beforeSwap`, the script drops the swap of an answer with a status of 400 or higher when `event.detail.elt` has `data-passive`.
- In `htmx:beforeRequest`, the script checks `data-passive` first. A poll thus neither shows nor clears the message `E-WEB-015`.
