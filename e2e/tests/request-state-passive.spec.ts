import {
  expect,
  test,
  type APIResponse,
  type BrowserContext,
  type Page,
  type Request,
  type Route,
} from '@playwright/test';

// ADR-0227 (bi), design D10, ADR-0158: `static/request-state.js` and the passive element of the
// link panel. The status part has `data-passive`, so a failed poll changes nothing on the page.
// - "A poll answer 502 with HX-Retarget": the proxy answer does not reach `#error-panel`.
// - "A poll with a network error": the page shows no message of a lost answer (E-WEB-015).
// - "A poll answer 204 with HX-Redirect": the page loads the password form (ADR-0228 (d)).
// The fake clock of the page fires the poll, and a page event marks the end of the request, so the
// test needs no fixed sleep.

/** The seed step and the login hash passwords, so a debug build of the dev server needs time. */
const SPEC_TIMEOUT_MS = 180_000;
/** The seeded Process engineer opens the page. The dev server seeds the login with `E2E_PASSWORD`. */
const WATCHER = 'engineer';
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
/** The fake time that the pause of the clock adds to the time of the page load. */
const PAUSE_MARGIN_MS = 500;
/** The path of the password form. A poll of a session with `must_change_password` gets this redirect. */
const PASSWORD_PATH = '/me/password';
/** The wait for the redirect. A page that ignores `HX-Redirect` then fails fast. */
const REDIRECT_TIMEOUT_MS = 10_000;
/** The status that the proxy gives when the server is down (api.md 5.1). */
const BAD_GATEWAY = 502;
/** The status of a poll answer that has no body and carries only `HX-Redirect`. */
const NO_CONTENT = 204;

/** The form of the password page. It exists only when the page rendered. */
const PASSWORD_FORM = '#password-form';

/** The status part of the link panel. */
const PANEL = '#machine-link-panel';
/** The error panel and the toast of the page frame. */
const ERROR_PANEL = '#error-panel';
const TOAST = '#toast';
/** The message of a lost answer (ADR-0158 (e)). */
const LOST_MESSAGE = '#error-panel [data-transport-error]';
/** The body of the answer that the proxy gives. It must never reach the page. */
const PROXY_BODY = '<p id="proxy-answer">Bad Gateway from the proxy</p>';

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

/** Makes a live machine with the form route and returns its code. */
async function createMachine(context: BrowserContext): Promise<string> {
  const code = `M${MACHINE_NUMBER_BASE + Math.floor(Math.random() * MACHINE_NUMBER_SPAN)}`;
  const created = await postForm(context, '/machines', {
    code,
    name: `Passive ${code}`,
    plc_platform: 'CodesysIec',
    string_encoding: 'Latin1',
    main_unit_name: 'Line',
  });
  expect(created.status(), `the form of the machine ${code} answers 303`).toBe(303);
  return code;
}

/** Opens the machine page with a fake clock that stands still, so the test fires the poll itself. */
async function openWithStoppedClock(page: Page, code: string): Promise<void> {
  await page.clock.install({ time: Date.now() });
  await page.goto(`/machines/${code}`);
  await expect(page.locator(PANEL)).toHaveAttribute('hx-trigger', `every ${POLL_INTERVAL_MS / 1000}s`);
  const now = await page.evaluate(() => Date.now());
  await page.clock.pauseAt(now + PAUSE_MARGIN_MS);
}

/** The parts of the page that a failed poll must not change. */
interface PageState {
  readonly panel: string;
  readonly errorPanel: string;
  readonly toast: string;
}

/** Reads the markup of the status part, of `#error-panel`, and of `#toast`. */
async function readState(page: Page): Promise<PageState> {
  return {
    panel: await page.locator(PANEL).evaluate((element) => element.outerHTML),
    errorPanel: await page.locator(ERROR_PANEL).evaluate((element) => element.innerHTML),
    toast: await page.locator(TOAST).evaluate((element) => element.innerHTML),
  };
}

/**
 * Answers each poll of the machine page with `answer` and counts the polls. Other requests of the
 * page go through.
 */
async function answerPolls(
  page: Page,
  code: string,
  answer: (route: Route) => Promise<void>,
): Promise<{ polls: () => number }> {
  let polls = 0;
  await page.route(
    (url) => url.pathname === `/machines/${code}`,
    async (route) => {
      if (!isPoll(route.request())) {
        await route.continue();
        return;
      }
      polls += 1;
      await answer(route);
    },
  );
  return { polls: () => polls };
}

/**
 * Fires one poll and waits until the page event `endEvent` fires. HTMX fires `htmx:afterRequest`
 * after the swap of an answer. After a network error it fires `htmx:sendError` after that event.
 */
async function firePollAndSettle(page: Page, endEvent: string): Promise<void> {
  const settled = page.evaluate(
    (name) =>
      new Promise<void>((resolve) => {
        document.addEventListener(name, () => resolve(), { once: true });
      }),
    endEvent,
  );
  await page.clock.runFor(ONE_POLL_MS);
  await settled;
}

test.describe('passive element of the link panel', () => {
  test('a poll answer 502 with HX-Retarget changes neither the status part, the error panel, nor the toast', async ({
    page,
    context,
  }) => {
    await signIn(context, page, WATCHER);
    const code = await createMachine(context);
    await openWithStoppedClock(page, code);
    const before = await readState(page);
    const proxy = await answerPolls(page, code, (route) =>
      route.fulfill({
        status: BAD_GATEWAY,
        contentType: 'text/html',
        headers: { 'HX-Retarget': ERROR_PANEL, 'HX-Reswap': 'innerHTML' },
        body: PROXY_BODY,
      }),
    );

    await firePollAndSettle(page, 'htmx:afterRequest');

    expect(proxy.polls(), 'the page sent one poll').toBe(1);
    await expect(page.locator('#proxy-answer'), 'the body of the 502 never reaches the page').toHaveCount(0);
    const after = await readState(page);
    expect(after.panel, 'the status part keeps its content and its render time').toBe(before.panel);
    expect(after.errorPanel, '#error-panel does not change').toBe(before.errorPanel);
    expect(after.toast, '#toast does not change').toBe(before.toast);
  });

  test('a poll with a network error shows no message of a lost answer', async ({ page, context }) => {
    await signIn(context, page, WATCHER);
    const code = await createMachine(context);
    await openWithStoppedClock(page, code);
    const before = await readState(page);
    const proxy = await answerPolls(page, code, (route) => route.abort('connectionfailed'));

    await firePollAndSettle(page, 'htmx:sendError');

    expect(proxy.polls(), 'the page sent one poll').toBe(1);
    await expect(page.locator(LOST_MESSAGE), 'the page shows no E-WEB-015').toHaveCount(0);
    await expect(page.locator(ERROR_PANEL)).not.toContainText('E-WEB-015');
    const after = await readState(page);
    expect(after.panel, 'the status part keeps its content').toBe(before.panel);
    expect(after.errorPanel, '#error-panel does not change').toBe(before.errorPanel);
    expect(after.toast, '#toast does not change').toBe(before.toast);
  });

  test('a poll answer 204 with HX-Redirect loads the password form', async ({ page, context }) => {
    await signIn(context, page, WATCHER);
    const code = await createMachine(context);
    await openWithStoppedClock(page, code);
    const server = await answerPolls(page, code, (route) =>
      route.fulfill({ status: NO_CONTENT, headers: { 'HX-Redirect': PASSWORD_PATH } }),
    );

    // The new page can end a `page.evaluate`, so the test does not use `firePollAndSettle`.
    await page.clock.runFor(ONE_POLL_MS);
    await page.waitForURL((url) => url.pathname === PASSWORD_PATH, {
      timeout: REDIRECT_TIMEOUT_MS,
    });

    await expect(page.locator(PASSWORD_FORM), 'the page renders the password form').toBeVisible();
    expect(server.polls(), 'the page sent one poll').toBe(1);
  });
});
