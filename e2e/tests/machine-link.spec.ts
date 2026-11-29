import {
  expect,
  test,
  type APIResponse,
  type Browser,
  type BrowserContext,
  type Page,
  type Request,
} from '@playwright/test';

// ADR-0227 (bf), design D10, spec web-ui "End of the poll": the poll fault cases of the link panel.
// - "Poll after an archive": another person archives the machine, the next poll of the old page
//   ends the polling with the terminal status part.
// - "Poll after a reuse of the code": a new machine gets the code. The old page shows no state of it.
// The fake clock of the page fires the poll, so the test needs no fixed sleep.

/** The seed step and the login hash passwords, so a debug build of the dev server needs time. */
const SPEC_TIMEOUT_MS = 180_000;
/** The seeded Process engineer opens the page. The dev server seeds the login with `E2E_PASSWORD`. */
const WATCHER = 'engineer';
/** The seeded Administrator is the other person. This person archives the machine. */
const ADMINISTRATOR = 'admin';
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

/** Archives the live machine with the form route. */
async function archiveMachine(context: BrowserContext, code: string): Promise<void> {
  const archived = await postForm(context, `/machines/${code}/archive`, {});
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
