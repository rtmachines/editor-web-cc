import {
  expect,
  test,
  type APIResponse,
  type Browser,
  type BrowserContext,
  type Locator,
  type Page,
  type Request,
} from '@playwright/test';
import { ADAPTER_LOGIN, AdapterClient } from './support/adapter-client';
import { machineIdOf as machineIdOfRequest } from './support/machine-id';

// ADR-0227 (bf), design D10, spec web-ui "End of the poll": the poll fault cases of the link panel.
// - "Poll after an archive": another person archives the machine, the next poll of the old page
//   ends the polling with the terminal status part.
// - "Poll after a reuse of the code": a new machine gets the code. The old page shows no state of it.
// The fake clock of the page fires the poll, so the test needs no fixed sleep.
// - "Load flow": a test client reports with Basic, a person asks for a load, the client claims it,
//   reads the v1 document, and sends the result. The link panel then shows `succeeded`.
// - "Cancel and release": the action part of the machine page (design D10). A person cancels a
//   pending request and releases a request whose result did not come. The focus of the cancel
//   button stays on it during two polls.

/** The seed step and the login hash passwords, so a debug build of the dev server needs time. */
const SPEC_TIMEOUT_MS = 180_000;
/** The seeded Process engineer opens the page. The dev server seeds the login with `E2E_PASSWORD`. */
const WATCHER = 'engineer';
/** The seeded Administrator is the other person. This person archives the machine. */
const ADMINISTRATOR = 'admin';
/** The seeded Operator has `RecipeLoadRequest` and asks for the load. */
const REQUESTER = 'operator';
/** The seeded machine of the dev server and its adapter account (ADR-0227). */
const LINKED_MACHINE = 'M12';
/** The browser sends this header on a same-origin form post. The CSRF layer checks it (api.md 7.3). */
const SAME_ORIGIN = 'same-origin';
/** A machine code is M and a number from 1 to 9999999. The test picks a number above this base. */
const MACHINE_NUMBER_BASE = 3_000_000;
const MACHINE_NUMBER_SPAN = 6_000_000;
/** The CSRF token sits in the `hx-headers` attribute of the body (api.md 7.3). */
const CSRF_HEADER_PATTERN = /hx-headers='\{"X-CSRF-Token":"([^"]+)"\}'/;
/** `ui.link_poll_interval` (reliability.md 7.11) in milliseconds. */
const POLL_INTERVAL_MS = 5_000;
/** The fake time that a test moves forward to fire one poll. It holds exactly one interval. */
const ONE_POLL_MS = POLL_INTERVAL_MS + 500;
/** The fake time that a test moves forward to show that no poll follows. It holds many intervals. */
const MANY_POLLS_MS = 10 * POLL_INTERVAL_MS;
/** The fake time that the pause of the clock adds to the time of the page load. */
const PAUSE_MARGIN_MS = 500;
/** The wait of a locator. A swap of HTMX needs a few milliseconds. */
const SWAP_WAIT_MS = 10_000;
/** The status of a poll that the server answers (api.md 7.2). */
const POLL_OK = 200;

/** The status part of the link panel. The terminal status part keeps its id (design-system.md 10.15). */
const PANEL = '#machine-link-panel';
/** The English text of the key `link-panel-machine-changed` (ADR-0227). */
const TERMINAL_TEXT = /The machine changed\. Reload the page/;

test.describe.configure({ mode: 'default' });
test.setTimeout(SPEC_TIMEOUT_MS);

/** True for the poll of the status part: a `GET` with `HX-Request` and `HX-Target` (api.md 7.2). */
function isPoll(request: Request): boolean {
  const headers = request.headers();
  return (
    request.method() === 'GET' &&
    headers['hx-request'] === 'true' &&
    headers['hx-target'] === 'machine-link-panel'
  );
}

/** Signs in through the login form of `page` and selects the language `en`. */
async function signIn(context: BrowserContext, page: Page, login: string): Promise<void> {
  await context.addCookies([{ name: 'recipe_lang', value: 'en', domain: '127.0.0.1', path: '/' }]);
  await page.goto('/login');
  await page.locator('#login').fill(login);
  await page.locator('#password').fill(process.env.E2E_PASSWORD ?? '');
  await page.locator('form[action="/login"] button[type="submit"]').click();
  await page.waitForURL((url) => url.pathname !== '/login');
}

/** One person with a browser session of their own. */
interface Person {
  readonly context: BrowserContext;
  readonly page: Page;
}

/** Opens a second browser context, so the second person has a session of their own. */
async function openPerson(browser: Browser, baseURL: string | undefined, login: string): Promise<Person> {
  const context = await browser.newContext({ baseURL });
  const page = await context.newPage();
  await signIn(context, page, login);
  return { context, page };
}

/** Posts a form of the app as the browser does, with the CSRF token of the session. */
async function postForm(
  context: BrowserContext,
  path: string,
  form: Record<string, string>,
): Promise<APIResponse> {
  const reply = await context.request.get('/machines');
  const csrf = CSRF_HEADER_PATTERN.exec(await reply.text())?.[1];
  if (!csrf) {
    throw new Error('The test found no CSRF token. The session may have expired.');
  }
  return context.request.post(path, {
    form,
    headers: { 'X-CSRF-Token': csrf, 'Sec-Fetch-Site': SAME_ORIGIN },
    maxRedirects: 0,
  });
}

/** Makes a machine with the form route and returns its code. */
async function createMachine(context: BrowserContext, code: string, label: string): Promise<void> {
  const created = await postForm(context, '/machines', {
    code,
    name: `${label} ${code}`,
    plc_platform: 'CodesysIec',
    string_encoding: 'Latin1',
    main_unit_name: 'Line',
  });
  expect(created.status(), `the form of ${label} ${code} answers 303`).toBe(303);
}

/** Archives the live machine with the form route. The form holds the `machine_id` of the page (ADR-0239 (a)). */
async function archiveMachine(context: BrowserContext, code: string): Promise<void> {
  const machineId = await machineIdOfRequest(context.request, code);
  const archived = await postForm(context, `/machines/${code}/archive`, { machine_id: machineId });
  expect(archived.status(), `the archive of ${code} answers 303`).toBe(303);
}

/** Reads the identifier that the status part of the machine page holds in `machine_id`. */
async function machineIdOf(page: Page, code: string): Promise<string> {
  await page.goto(`/machines/${code}`);
  const id = await page.locator(`${PANEL} input[name="machine_id"]`).inputValue();
  expect(id, `the status part of ${code} holds a machine_id`).not.toBe('');
  return id;
}

/** Returns a code that no other spec and no earlier run uses. */
function freshCode(): string {
  return `M${MACHINE_NUMBER_BASE + Math.floor(Math.random() * MACHINE_NUMBER_SPAN)}`;
}

/**
 * Opens the machine page with a fake clock that stands still, so the page sends no poll by itself.
 * The test then fires the poll with {@link firePoll}.
 */
async function openWithStoppedClock(page: Page, code: string): Promise<void> {
  await page.clock.install({ time: Date.now() });
  await page.goto(`/machines/${code}`);
  await expect(page.locator(PANEL)).toHaveAttribute('hx-trigger', `every ${POLL_INTERVAL_MS / 1000}s`);
  const now = await page.evaluate(() => Date.now());
  await page.clock.pauseAt(now + PAUSE_MARGIN_MS);
}

/** Moves the fake clock by one poll interval and returns the response to the poll that this fires. */
async function firePoll(page: Page): Promise<{ request: Request; body: string; status: number }> {
  const answer = page.waitForResponse((response) => isPoll(response.request()), {
    timeout: SWAP_WAIT_MS,
  });
  await page.clock.runFor(ONE_POLL_MS);
  const response = await answer;
  return { request: response.request(), body: await response.text(), status: response.status() };
}

/** Asserts that the status part is the terminal status part: a notice without `hx-get` and `hx-trigger`. */
async function expectTerminalStatusPart(page: Page): Promise<void> {
  const panel = page.locator(PANEL);
  const options = { timeout: SWAP_WAIT_MS };
  await expect(panel, 'the poll gives the terminal status part, which says the machine changed').toContainText(
    TERMINAL_TEXT,
    options,
  );
  await expect(panel, 'the terminal status part has no hx-get').not.toHaveAttribute('hx-get', /.*/, options);
  await expect(panel, 'the terminal status part has no hx-trigger').not.toHaveAttribute(
    'hx-trigger',
    /.*/,
    options,
  );
  await expect(panel.locator('dl, input[name="machine_id"]'), 'the terminal status part has no state').toHaveCount(
    0,
    options,
  );
}

test.describe('poll faults of the link panel', () => {
  test('an archive by another person ends the polling with the terminal status part', async ({
    page,
    context,
    browser,
    baseURL,
  }) => {
    const code = freshCode();
    await signIn(context, page, WATCHER);
    await createMachine(context, code, 'Poll');
    const oldId = await machineIdOf(page, code);
    const polls: Request[] = [];
    page.on('request', (request) => {
      if (isPoll(request)) {
        polls.push(request);
      }
    });
    await openWithStoppedClock(page, code);
    expect(polls, 'the stopped clock sends no poll before the archive').toHaveLength(0);

    // Step 2: another person archives the machine.
    const other = await openPerson(browser, baseURL, ADMINISTRATOR);
    try {
      await archiveMachine(other.context, code);

      // Step 3: the next poll of the first page gives the terminal status part.
      const poll = await firePoll(page);
      expect(new URL(poll.request.url()).searchParams.get('machine_id')).toBe(oldId);
      await expectTerminalStatusPart(page);
      expect(poll.status, 'the poll of an archived machine answers 200').toBe(POLL_OK);
      expect(polls, 'one poll ended the polling').toHaveLength(1);
      await page.clock.runFor(MANY_POLLS_MS);
      expect(polls, 'no further poll follows the terminal status part').toHaveLength(1);

      // Step 4: a new machine with the same code shows no state on the old page.
      await createMachine(other.context, code, 'Reuse');
      await page.clock.runFor(MANY_POLLS_MS);
      expect(polls, 'the old page sends no poll for the new machine').toHaveLength(1);
      await expectTerminalStatusPart(page);
    } finally {
      await other.context.close();
    }
  });

  test('after a reuse of the code the old page shows no state of the new machine', async ({
    page,
    context,
    browser,
    baseURL,
  }) => {
    const code = freshCode();
    await signIn(context, page, WATCHER);
    await createMachine(context, code, 'Old');
    const oldId = await machineIdOf(page, code);
    await openWithStoppedClock(page, code);

    // Another person archives the machine and makes a new machine with the same code.
    const other = await openPerson(browser, baseURL, ADMINISTRATOR);
    try {
      await archiveMachine(other.context, code);
      await createMachine(other.context, code, 'New');
      await other.page.goto(`/machines/${code}`);
      const newId = await other.page.locator(`${PANEL} input[name="machine_id"]`).inputValue();
      expect(newId, 'the new machine has an identifier of its own').not.toBe(oldId);

      // The next poll of the old page sends the old identifier to the route of the code.
      const poll = await firePoll(page);
      expect(new URL(poll.request.url()).pathname).toBe(`/machines/${code}`);
      expect(new URL(poll.request.url()).searchParams.get('machine_id')).toBe(oldId);
      await expectTerminalStatusPart(page);
      expect(poll.status, 'the poll with the old machine_id answers 200').toBe(POLL_OK);
      expect(poll.body, 'the answer holds no identifier of the new machine').not.toContain(newId);
      await expect(page.locator(PANEL)).not.toContainText(`Reuse ${code}`);
    } finally {
      await other.context.close();
    }
  });
});

/** A reference number is R- and digits. The test picks a number above this base, so no run collides. */
const REFERENCE_NUMBER_BASE = 5_000_000;
const REFERENCE_NUMBER_SPAN = 4_000_000;
/** The `row_version` field of a draft form or an approve form. */
const ROW_VERSION_PATTERN = /name="row_version" value="(\d+)"/;
/** The wait for the adapter to see a fresh row after an earlier run of another adapter (D5). */
const STALE_WAIT_MS = 40_000;
const STALE_POLL_MS = 2_000;
/** The form of the load request on the version page (D10). */
const LOAD_FORM = '#version-load form[action$="/versions/1/load"]';
/** The English word of the effective state `succeeded` (key `load-state-succeeded`). */
const SUCCEEDED_TEXT = /Succeeded/;

/** Reads the `row_version` of a form page. */
async function rowVersionOf(context: BrowserContext, path: string): Promise<string> {
  const reply = await context.request.get(path);
  const version = ROW_VERSION_PATTERN.exec(await reply.text())?.[1];
  if (!version) {
    throw new Error(`The test found no row_version on ${path}.`);
  }
  return version;
}

/** Makes a recipe on `M12` with one approved version. The Process engineer edits, the Administrator approves. */
async function seedApprovedRecipe(
  engineer: BrowserContext,
  administrator: BrowserContext,
  reference: string,
): Promise<string> {
  const versions = `/recipes/${reference}/versions`;
  const created = await postForm(engineer, '/recipes', {
    machine_id: await machineIdOfRequest(administrator.request, LINKED_MACHINE),
    reference_number: reference,
    name: `Load ${reference}`,
    change_note: 'Load flow of the browser suite',
  });
  expect(created.status(), 'the recipe form answers 303').toBe(303);
  const parameter = await postForm(engineer, `${versions}/1/parameters`, {
    row_version: await rowVersionOf(engineer, `${versions}/1/parameters/new`),
    unit_path: 'U1',
    tag: 'SPEED',
    name_en: 'Speed',
    description_en: 'Line speed',
    type: 'INT',
    value_type: 'INT',
    ordinal: '0',
    value: '1200',
    'limits[0].leaf_path': '',
    'limits[0].min': '0',
    'limits[0].max': '3000',
  });
  expect(parameter.status(), 'the parameter form answers 303').toBe(303);
  const approved = await postForm(administrator, `${versions}/1/approve`, {
    row_version: await rowVersionOf(administrator, `${versions}/1/approve`),
    allow_outdated: 'false',
  });
  expect(approved.status(), 'the approve form answers 200 with the version page').toBe(200);
  return `${versions}/1`;
}

test.describe('load flow of the link panel', () => {
  test('a person asks for a load, the adapter claims and reports it, and the panel shows succeeded', async ({
    page,
    context,
    browser,
    baseURL,
  }) => {
    if (!baseURL) {
      throw new Error('The test needs a baseURL.');
    }
    const reference = `R-${REFERENCE_NUMBER_BASE + Math.floor(Math.random() * REFERENCE_NUMBER_SPAN)}`;
    const engineer = await openPerson(browser, baseURL, WATCHER);
    const administrator = await openPerson(browser, baseURL, ADMINISTRATOR);
    const client = await AdapterClient.create(baseURL, ADAPTER_LOGIN, process.env.E2E_PASSWORD ?? '');
    try {
      const versionPath = await seedApprovedRecipe(engineer.context, administrator.context, reference);
      // The login is slow in a debug build, so the requester signs in before the first report.
      await signIn(context, page, REQUESTER);

      // Step 1: the test client reports `M12` with Basic. An earlier run can leave a fresh row of
      // another run, so the first report waits until that row is stale (D5).
      await expect
        .poll(async () => (await client.report(LINKED_MACHINE, 'ready_for_changeover')).entry_result, {
          timeout: STALE_WAIT_MS,
          intervals: [STALE_POLL_MS],
          message: 'the first report applies',
        })
        .toBeNull();

      // Step 2: the person opens the approved version page and asks for the load.
      await page.goto(versionPath);
      const form = page.locator(LOAD_FORM);
      await expect(form, 'the version page holds the load form').toBeVisible({ timeout: SWAP_WAIT_MS });
      const loadRequestId = await form.locator('input[name="load_request_id"]').inputValue();
      await form.locator('button[type="submit"]').click();
      await expect(page.locator('#version-load'), 'the answer names the request').toContainText(/Pending/, {
        timeout: SWAP_WAIT_MS,
      });
      await expect(page.locator(LOAD_FORM), 'the answer holds a fresh load form').toBeVisible();
      expect(
        await page.locator(`${LOAD_FORM} input[name="load_request_id"]`).inputValue(),
        'the fresh form has a new load_request_id',
      ).not.toBe(loadRequestId);

      // Step 3: the next report shows the pending request. The client claims it and reads the document.
      const pending = (await client.report(LINKED_MACHINE, 'ready_for_changeover')).pending;
      expect(pending?.request_id, 'the report names the request of the form').toBe(loadRequestId);
      const claim = await client.claim(loadRequestId);
      expect(claim.document).toBe(`/export/v1/machines/${LINKED_MACHINE}/recipes/${reference}/approved`);
      const document = await client.readDocument(claim.document);
      expect(document.loadable, 'the v1 document is loadable').toBe(true);
      expect(document.content_sha256, 'the document has the hash of the claim').toBe(claim.content_sha256);
      expect(document.version.number).toBe(claim.version);
      expect(document.parameters.length, 'the document holds the parameter').toBeGreaterThan(0);

      // Step 4: the client sends the result `succeeded` with the hash of the claim.
      expect(await client.reportSucceeded(loadRequestId, claim.content_sha256)).toEqual({ outcome: 'succeeded' });

      // Step 5: the link panel of the machine page shows `succeeded`.
      await page.goto(`/machines/${LINKED_MACHINE}`);
      const lastFinished = page.locator(`${PANEL} dt`, { hasText: 'Last finished load request' }).locator('xpath=following-sibling::dd[1]');
      await expect(lastFinished, 'the panel shows succeeded').toContainText(SUCCEEDED_TEXT, {
        timeout: SWAP_WAIT_MS,
      });
      await expect(lastFinished).toContainText(reference);
    } finally {
      await client.dispose();
      await engineer.context.close();
      await administrator.context.close();
    }
  });
});

/** The action part of the machine page. It stands outside the polled status part (design D10). */
const ACTIONS = '#machine-link-actions';
/** The route of the cancel form and the route of the release form end with these words (design D10). */
const CANCEL_SUFFIX = '/cancel';
const RELEASE_SUFFIX = '/release';
/** The English words of the request states and of the empty item (keys `load-state-*`, `link-request-none`). */
const UNKNOWN_TEXT = /Unknown result/;
const CANCELLED_TEXT = /Cancelled/;
const RELEASED_TEXT = /Released/;
const NONE_TEXT = /None/;
/** `machine_link.claim_timeout` (reliability.md 7.11) plus a margin. A stale pending request ends then. */
const CLAIM_TIMEOUT_WAIT_MS = 75_000;
/** `machine_link.result_timeout` (reliability.md 7.11) is 120 s. The dev server follows the wall clock. */
const RESULT_TIMEOUT_WAIT_MS = 150_000;
/** The time of the whole release case: a seed, a stale wait, and the result timeout. */
const RELEASE_CASE_TIMEOUT_MS = 420_000;
/** The fake time that lets HTMX settle a swap after an answer arrived. It is shorter than one poll. */
const SETTLE_MS = 100;

/** The `dd` that follows the `dt` with the text `term` in the status part. */
function definitionOf(page: Page, term: string): Locator {
  return page.locator(`${PANEL} dt`, { hasText: term }).locator('xpath=following-sibling::dd[1]');
}

/** The form of the action part that posts to a route which ends with `suffix`. */
function actionForm(page: Page, suffix: string): Locator {
  return page.locator(`${ACTIONS} form[action$="${suffix}"]`);
}

/** The summary that opens the danger disclosure of the form with `suffix`. The summary may stand outside the form. */
function disclosureSummary(page: Page, suffix: string): Locator {
  return page
    .locator(`${ACTIONS} details:has(form[action$="${suffix}"]), ${ACTIONS} form[action$="${suffix}"] details`)
    .first()
    .locator('summary');
}

/** Everything that one cancel or release case needs, with the sessions of the other persons. */
interface LoadSetup {
  readonly reference: string;
  readonly versionPath: string;
  readonly close: () => Promise<void>;
}

/** Makes an approved recipe on `M12` and returns its version page. The caller closes the sessions. */
async function prepareApprovedRecipe(browser: Browser, baseURL: string): Promise<LoadSetup> {
  const reference = `R-${REFERENCE_NUMBER_BASE + Math.floor(Math.random() * REFERENCE_NUMBER_SPAN)}`;
  const engineer = await openPerson(browser, baseURL, WATCHER);
  const administrator = await openPerson(browser, baseURL, ADMINISTRATOR);
  try {
    const versionPath = await seedApprovedRecipe(engineer.context, administrator.context, reference);
    return {
      reference,
      versionPath,
      close: async () => {
        await engineer.context.close();
        await administrator.context.close();
      },
    };
  } catch (error) {
    await engineer.context.close();
    await administrator.context.close();
    throw error;
  }
}

/**
 * Waits until the machine page shows no active request. An aborted earlier run can leave a request.
 * A pending request is cancelled and an unknown request is released first, so the case starts clean.
 * A claimed request still needs the wait, because it becomes unknown only after the result deadline.
 */
async function awaitNoActiveRequest(page: Page, context: BrowserContext): Promise<void> {
  await page.goto(`/machines/${LINKED_MACHINE}`);
  for (const suffix of [CANCEL_SUFFIX, RELEASE_SUFFIX]) {
    const leftover = actionForm(page, suffix);
    if ((await leftover.count()) > 0) {
      const action = await leftover.getAttribute('action');
      if (action) {
        await postForm(context, action, {});
      }
      await page.goto(`/machines/${LINKED_MACHINE}`);
    }
  }
  await expect(
    definitionOf(page, 'Active load request'),
    'an earlier case left no active request on the machine',
  ).toContainText(NONE_TEXT, { timeout: CLAIM_TIMEOUT_WAIT_MS });
}

/**
 * Sends a fresh report and asks for the load of `versionPath` with the load form.
 * The first report waits until a row of an earlier run is stale (D5). Returns the request id.
 */
async function askForLoad(page: Page, client: AdapterClient, versionPath: string): Promise<string> {
  await expect
    .poll(async () => (await client.report(LINKED_MACHINE, 'ready_for_changeover')).entry_result, {
      timeout: STALE_WAIT_MS,
      intervals: [STALE_POLL_MS],
      message: 'the report applies',
    })
    .toBeNull();
  await page.goto(versionPath);
  const form = page.locator(LOAD_FORM);
  await expect(form, 'the version page holds the load form').toBeVisible({ timeout: SWAP_WAIT_MS });
  const requestId = await form.locator('input[name="load_request_id"]').inputValue();
  await form.locator('button[type="submit"]').click();
  await expect(page.locator('#version-load'), 'the answer names the request').toContainText(/Pending/, {
    timeout: SWAP_WAIT_MS,
  });
  return requestId;
}

/** Lets HTMX settle the swap of an answer while the fake clock stands still. */
async function settleSwap(page: Page): Promise<void> {
  await page.clock.runFor(SETTLE_MS);
}

test.describe('cancel and release of the link panel', () => {
  let client: AdapterClient;

  test.beforeAll(async ({ baseURL }) => {
    if (!baseURL) {
      throw new Error('The test needs a baseURL.');
    }
    client = await AdapterClient.create(baseURL, ADAPTER_LOGIN, process.env.E2E_PASSWORD ?? '');
  });

  test.afterAll(async () => {
    await client.dispose();
  });

  test('a cancel of a pending request, then two polls update the status part at the same address', async ({
    page,
    context,
    browser,
    baseURL,
  }) => {
    if (!baseURL) {
      throw new Error('The test needs a baseURL.');
    }
    const setup = await prepareApprovedRecipe(browser, baseURL);
    try {
      await signIn(context, page, REQUESTER);
      await awaitNoActiveRequest(page, context);
      const requestId = await askForLoad(page, client, setup.versionPath);

      // Step 1: the machine page holds the cancel form of the pending request.
      await openWithStoppedClock(page, LINKED_MACHINE);
      const cancelForm = actionForm(page, CANCEL_SUFFIX);
      await expect(cancelForm, 'the action part holds the cancel form').toHaveCount(1, { timeout: SWAP_WAIT_MS });
      await expect(cancelForm).toHaveAttribute('action', `/machines/${LINKED_MACHINE}/load-requests/${requestId}/cancel`);
      await expect(definitionOf(page, 'Active load request')).toContainText(/Pending/);
      const historyLength = await page.evaluate(() => window.history.length);

      // Step 2: the person opens the disclosure and cancels. The answer is a fresh action part.
      await disclosureSummary(page, CANCEL_SUFFIX).click();
      const answered = page.waitForResponse(
        (response) => response.request().method() === 'POST' && response.url().endsWith(CANCEL_SUFFIX),
        { timeout: SWAP_WAIT_MS },
      );
      await cancelForm.locator('button[type="submit"]').click();
      expect((await answered).status(), 'the cancel answers 200 with the action part').toBe(POLL_OK);
      await settleSwap(page);
      await expect(actionForm(page, CANCEL_SUFFIX), 'the fresh action part holds no cancel form').toHaveCount(0);
      await expect(page.locator(ACTIONS), 'the fresh action part replaced the old one').toBeAttached();

      // Step 3: two polls update the status part. The address and the history do not change.
      for (const round of [1, 2]) {
        const poll = await firePoll(page);
        expect(poll.status, `poll ${round} answers 200`).toBe(POLL_OK);
        const finished = definitionOf(page, 'Last finished load request');
        await expect(finished, `poll ${round} shows the cancel`).toContainText(CANCELLED_TEXT, {
          timeout: SWAP_WAIT_MS,
        });
        await expect(finished, `poll ${round} names the cancelled request`).toContainText(setup.reference);
        await expect(definitionOf(page, 'Active load request')).toContainText(NONE_TEXT);
        await expect(page.locator(PANEL)).toHaveAttribute('hx-trigger', `every ${POLL_INTERVAL_MS / 1000}s`);
        expect(new URL(page.url()).pathname, `the address stays after poll ${round}`).toBe(`/machines/${LINKED_MACHINE}`);
        expect(await page.evaluate(() => window.history.length), 'no poll or form pushes a history entry').toBe(
          historyLength,
        );
      }
    } finally {
      await setup.close();
    }
  });

  test('the focus of the cancel button stays on it during two polls', async ({
    page,
    context,
    browser,
    baseURL,
  }) => {
    if (!baseURL) {
      throw new Error('The test needs a baseURL.');
    }
    const setup = await prepareApprovedRecipe(browser, baseURL);
    let cancelAction: string | null = null;
    try {
      await signIn(context, page, REQUESTER);
      await awaitNoActiveRequest(page, context);
      await askForLoad(page, client, setup.versionPath);
      await openWithStoppedClock(page, LINKED_MACHINE);

      // Step 1: the person opens the disclosure and puts the focus on the cancel button.
      const cancelForm = actionForm(page, CANCEL_SUFFIX);
      await expect(cancelForm, 'the action part holds the cancel form').toHaveCount(1, { timeout: SWAP_WAIT_MS });
      cancelAction = await cancelForm.getAttribute('action');
      await disclosureSummary(page, CANCEL_SUFFIX).click();
      const button = cancelForm.locator('button[type="submit"]');
      await button.focus();
      await expect(button, 'the cancel button has the focus').toBeFocused();

      // Step 2: two polls replace the status part. The action part and the focus stay.
      for (const round of [1, 2]) {
        const poll = await firePoll(page);
        expect(poll.status, `poll ${round} answers 200`).toBe(POLL_OK);
        await expect(page.locator(PANEL)).toHaveAttribute('hx-trigger', `every ${POLL_INTERVAL_MS / 1000}s`);
        await expect(button, `the cancel button keeps the focus after poll ${round}`).toBeFocused();
        expect(
          await button.evaluate((element) => element.isConnected && element === document.activeElement),
          `the same button element holds the focus after poll ${round}`,
        ).toBe(true);
        await expect(cancelForm, `the cancel form stays after poll ${round}`).toHaveCount(1);
      }
    } finally {
      // Ends the pending request, so the next case finds no active request.
      if (cancelAction) {
        await postForm(context, cancelAction, {});
      }
      await setup.close();
    }
  });

  test('a release after an unknown result ends the request', async ({ page, context, browser, baseURL }) => {
    test.setTimeout(RELEASE_CASE_TIMEOUT_MS);
    if (!baseURL) {
      throw new Error('The test needs a baseURL.');
    }
    const setup = await prepareApprovedRecipe(browser, baseURL);
    try {
      await signIn(context, page, REQUESTER);
      await awaitNoActiveRequest(page, context);

      // Step 1: the request is claimed and the client sends no result.
      const requestId = await askForLoad(page, client, setup.versionPath);
      const pending = (await client.report(LINKED_MACHINE, 'ready_for_changeover')).pending;
      expect(pending?.request_id, 'the report names the request of the form').toBe(requestId);
      await client.claim(requestId);

      // Step 2: the result deadline passes. The server clock follows the wall clock, so the test waits for it.
      // The panel polls itself with the real clock, so the status part shows the unknown result.
      await page.goto(`/machines/${LINKED_MACHINE}`);
      const active = definitionOf(page, 'Active load request');
      await expect(active, 'the panel shows unknown after the result deadline').toContainText(UNKNOWN_TEXT, {
        timeout: RESULT_TIMEOUT_WAIT_MS,
      });
      await expect(active, 'the panel names the unknown request').toContainText(setup.reference);
      // The action part does not poll, so a new load shows the release form.
      await page.goto(`/machines/${LINKED_MACHINE}`);
      await expect(definitionOf(page, 'Active load request'), 'the page shows unknown').toContainText(UNKNOWN_TEXT);

      // Step 3: the action part holds the release form, and the person releases the request.
      const releaseForm = actionForm(page, RELEASE_SUFFIX);
      await expect(releaseForm, 'the action part holds the release form').toHaveCount(1, { timeout: SWAP_WAIT_MS });
      await expect(releaseForm).toHaveAttribute('action', `/machines/${LINKED_MACHINE}/load-requests/${requestId}/release`);
      await disclosureSummary(page, RELEASE_SUFFIX).click();
      await releaseForm.locator('button[type="submit"]').click();

      // Step 4: the fresh action part holds no form. The next poll shows the released request.
      await expect(actionForm(page, RELEASE_SUFFIX), 'the fresh action part holds no release form').toHaveCount(0, {
        timeout: SWAP_WAIT_MS,
      });
      const finished = definitionOf(page, 'Last finished load request');
      await expect(finished, 'the panel shows released').toContainText(RELEASED_TEXT, {
        timeout: POLL_INTERVAL_MS + SWAP_WAIT_MS,
      });
      await expect(finished, 'the panel names the released request').toContainText(setup.reference);
      await expect(definitionOf(page, 'Active load request')).toContainText(NONE_TEXT);
      expect(new URL(page.url()).pathname, 'the address stays').toBe(`/machines/${LINKED_MACHINE}`);
    } finally {
      await setup.close();
    }
  });
});
