import { expect, test, type APIResponse, type BrowserContext, type Page, type Request } from '@playwright/test';
import { machineIdOf } from './support/machine-id';
import { adminCookies, seedSweepData } from './support/pages';

// ADR-0108: the version page cuts a long value, the type page shows the S7 layout, and the compare
// form of the version page ends on the diff page. The seed step is the one of the page sweep.
// ADR-0231: the parameter form holds the optional field `plc_symbol`, the form refuses a second
// symbol of a version that differs only in letter case, and the version table shows the symbol.

/** The seed step hashes passwords, so a debug build of the dev server needs time. */
const SEED_TIMEOUT_MS = 180_000;
/** The recipe, the machine, and the type that the seed step makes (see `support/pages.ts`). */
const RECIPE = 'R-500';
const NOTE_RECIPE = 'R-501';
const MACHINE = 'M7';
const S7_STRUCT = 'ST_Panel';
/** The setting `table.value_chars` of `reliability.md` section 7.11, in characters. */
const VALUE_CHARS = 64;
const ELLIPSIS = '…';
/** The login of the seeded Process engineer. The dev server seeds it with `E2E_PASSWORD`. */
const ENGINEER = 'engineer';
/** The browser sends this header on a same-origin form post. The CSRF layer checks it (api.md 7.3). */
const SAME_ORIGIN = 'same-origin';
/** The CSRF token sits in the `hx-headers` attribute of the body (api.md 7.3). */
const CSRF_HEADER_PATTERN = /hx-headers='\{"X-CSRF-Token":"([^"]+)"\}'/;
/** The `row_version` field of an approve form. */
const ROW_VERSION_PATTERN = /name="row_version" value="(\d+)"/;
/** A machine code is M and a number, a reference number is R- and a number. The test picks high numbers. */
const NUMBER_BASE = 3_000_000;
const NUMBER_SPAN = 6_000_000;
/** The symbol of the first parameter, the same symbol in another case, and the label of the field (en). */
const SYMBOL = 'MAIN.Speed';
const SYMBOL_OTHER_CASE = 'main.speed';
const SYMBOL_LABEL = 'PLC symbol';
const DUPLICATE_SYMBOL_CODE = 'E-RCP-059';
const SPEC_TIMEOUT_MS = 180_000;

test.describe.configure({ mode: 'default' });

test.beforeAll(async ({ browser }, testInfo) => {
  test.setTimeout(SEED_TIMEOUT_MS);
  const baseURL = testInfo.project.use.baseURL;
  const password = process.env.E2E_PASSWORD;
  if (!baseURL || !password) {
    throw new Error('The version specs need the baseURL of the config and E2E_PASSWORD.');
  }
  await seedSweepData(browser, baseURL, password);
});

/** Signs in as `admin` and selects the language `en`, so the texts below do not depend on `pl`. */
async function signInInEnglish({ context }: { context: BrowserContext }): Promise<void> {
  await context.addCookies([
    ...adminCookies(),
    { name: 'recipe_lang', value: 'en', domain: '127.0.0.1', path: '/' },
  ]);
}

test.describe('version and type pages, language en', () => {
  test.beforeEach(signInInEnglish);

  test('version page cuts a long value at the limit and ends it with an ellipsis', async ({ page }) => {
    await page.goto(`/recipes/${NOTE_RECIPE}/versions/1`);
    const cell = page.locator('tr', { hasText: 'NOTE' }).locator('td', { hasText: ELLIPSIS });
    await expect(cell).toHaveCount(1);
    const text = (await cell.innerText()).trim();
    expect(text.endsWith(ELLIPSIS)).toBe(true);
    expect(text.length).toBe(VALUE_CHARS + ELLIPSIS.length);
  });

  test('type page of an S7 struct shows the S7 layout and its size', async ({ page }) => {
    await page.goto(`/machines/${MACHINE}/types/${S7_STRUCT}`);
    const layout = page.getByRole('region', { name: 'S7 layout' });
    await expect(layout).toBeVisible();
    await expect(layout.locator('tbody tr').first().locator('td').nth(2)).toHaveText('0.0');
    await expect(page.getByText(/The type has a size of \d+ bytes\./)).toBeVisible();
  });

  test('Add a parameter from a page after the last page saves with one fields POST and one save POST', async ({
    page,
  }) => {
    // The seed draft holds two parameters, so the page 2 lies after the last page and has no #parameter-rows.
    const stamp = Date.now();
    const tag = `STALE${stamp}`;
    // An INT takes 2 bytes on an even offset. The offset follows the stamp, so a rerun on the same server finds a free address (ADR-0149).
    const address = `DB9.DBW${(stamp % 32000) * 2}`;
    const consoleLines: string[] = [];
    const posts: Request[] = [];
    page.on('console', (message) => consoleLines.push(`${message.type()}: ${message.text()}`));
    page.on('request', (request) => {
      if (request.method() === 'POST') {
        posts.push(request);
      }
    });

    await page.goto(`/recipes/${RECIPE}/versions/2?page=2`);
    await expect(page.locator('#parameter-rows')).toHaveCount(0);
    await page.locator('a[href$="/parameters/new"]').click();
    const form = page.locator('#parameter-new-form');
    await expect(form).toBeVisible();
    await form.locator('#tag').fill(tag);
    await form.locator('#name_en').fill('Added from a stale page');
    await form.locator('#description_en').fill('Added from a stale page');
    await form.locator('#type').fill('INT');
    // The machine M7 is an S7 machine, so the parameter needs a PLC address.
    await form.locator('#s7_address').fill(address);
    await form.locator('#parameter-show-fields').click();
    await expect(form.locator('#value-0')).toBeVisible();
    await form.locator('#value-0').fill('5');
    await page.locator('#parameter-add-submit').click();

    await expect(page.locator('#parameter-rows a', { hasText: tag })).toBeVisible();
    const bodies = posts.map((request) => new URLSearchParams(request.postData() ?? ''));
    expect(bodies.filter((body) => body.get('fields') === '1'), 'POST with fields=1').toHaveLength(1);
    expect(bodies.filter((body) => !body.has('fields') && body.get('tag') === tag), 'POST that saves').toHaveLength(1);
    expect(posts, 'every POST of the flow').toHaveLength(2);
    expect(consoleLines.filter((line) => line.includes('htmx:targetError')), 'htmx:targetError').toEqual([]);
    expect(consoleLines.filter((line) => line.startsWith('error')), 'console errors').toEqual([]);
  });

  test('compare form ends on the diff page and the address bar holds its address', async ({ page }) => {
    await page.goto(`/recipes/${RECIPE}/versions/2`);
    // A marker on the window object survives a boosted swap and is lost by a full page load.
    await page.evaluate(() => {
      (window as unknown as { __boosted: boolean }).__boosted = true;
    });
    const form = page.locator('form[action$="/compare"]');
    await expect(form).toBeVisible();
    // The lower number first: the route sorts the numbers, so the address names 2 before 1.
    await form.locator('select[name="n"]').selectOption('1');
    await form.locator('select[name="m"]').selectOption('2');
    const request = page.waitForRequest((candidate) => new URL(candidate.url()).pathname.endsWith('/compare'));
    await form.locator('button[type="submit"]').click();
    expect((await request).headers()['hx-request'], 'the compare request is boosted').toBe('true');

    const diffPath = `/recipes/${RECIPE}/versions/2/diff/1`;
    await expect(page.locator('h1')).toHaveText(`Changes of version 2 of recipe ${RECIPE} against version 1`);
    expect(new URL(page.url()).pathname).toBe(diffPath);
    expect(await page.evaluate(() => (window as unknown as { __boosted?: boolean }).__boosted)).toBe(true);
  });
});

/** Posts a form of the app as the browser does, with the CSRF token of the session. */
async function postForm(
  context: BrowserContext,
  path: string,
  form: Record<string, string>,
): Promise<APIResponse> {
  const csrf = CSRF_HEADER_PATTERN.exec(await (await context.request.get('/machines')).text())?.[1];
  if (!csrf) {
    throw new Error('The test found no CSRF token. The session may have expired.');
  }
  return context.request.post(path, {
    form,
    headers: { 'X-CSRF-Token': csrf, 'Sec-Fetch-Site': SAME_ORIGIN },
    maxRedirects: 0,
  });
}

/** Fills the new INT parameter form, shows the value field, sets limits 0 to 10, and fills the value 5. The symbol is optional. */
async function fillParameterForm(page: Page, tag: string, symbol: string): Promise<void> {
  const form = page.locator('#parameter-new-form');
  await expect(form).toBeVisible();
  await form.locator('#tag').fill(tag);
  await form.locator('#name_en').fill(`Parameter ${tag}`);
  await form.locator('#description_en').fill(`Parameter ${tag}`);
  await form.locator('#type').fill('INT');
  // The label is the accessible name of the field, so a screen reader and this test find it the same way.
  await expect(form.getByLabel(SYMBOL_LABEL)).toBeVisible();
  await form.locator('[name="plc_symbol"]').fill(symbol);
  await form.locator('#parameter-show-fields').click();
  await expect(form.locator('#value-0')).toBeVisible();
  await form.locator('#value-0').fill('5');
  // A parameter without a process limit makes the approve page refuse the version (E-RCP-016).
  await form.locator('#limits-0-min').fill('0');
  await form.locator('#limits-0-max').fill('10');
}

test.describe('PLC symbol of a parameter, language en', () => {
  test.setTimeout(SPEC_TIMEOUT_MS);

  test('the form refuses a symbol in another case with E-RCP-059 and the version table shows the symbol', async ({
    browser,
    baseURL,
  }) => {
    const password = process.env.E2E_PASSWORD;
    if (!baseURL || !password) {
      throw new Error('The symbol spec needs the baseURL of the config and E2E_PASSWORD.');
    }
    const language = { name: 'recipe_lang', value: 'en', domain: '127.0.0.1', path: '/' };
    const engineerContext = await browser.newContext({ baseURL });
    const adminContext = await browser.newContext({ baseURL });
    try {
      await engineerContext.addCookies([language]);
      await adminContext.addCookies([...adminCookies(), language]);
      const page = await engineerContext.newPage();
      await page.goto('/login');
      await page.locator('#login').fill(ENGINEER);
      await page.locator('#password').fill(password);
      await page.locator('form[action="/login"] button[type="submit"]').click();
      await page.waitForURL((url) => url.pathname !== '/login');

      // Arrange: a TwinCat3 machine has no S7 address, so the symbol is the only PLC name of the form.
      const number = NUMBER_BASE + Math.floor(Math.random() * NUMBER_SPAN);
      const reference = `R-${number}`;
      const version = `/recipes/${reference}/versions/1`;
      const machine = await postForm(engineerContext, '/machines', {
        code: `M${number}`,
        name: `Symbol line M${number}`,
        plc_platform: 'TwinCat3',
        string_encoding: 'Latin1',
        main_unit_name: 'Line',
      });
      expect(machine.status(), 'the machine form answers 303').toBe(303);
      const recipe = await postForm(engineerContext, '/recipes', {
        machine_id: await machineIdOf(adminContext.request, `M${number}`),
        reference_number: reference,
        name: `Symbol recipe ${reference}`,
        change_note: 'Symbol flow of the browser suite',
      });
      expect(recipe.status(), 'the recipe form answers 303').toBe(303);

      // Act 1: add the parameter SPEED with the symbol.
      await page.goto(`${version}/parameters/new?unit=U1`);
      await fillParameterForm(page, 'SPEED', SYMBOL);
      await page.locator('#parameter-add-submit').click();
      const speedRow = page.locator('#parameter-rows tr', { hasText: 'SPEED' });
      await expect(speedRow).toContainText(SYMBOL);

      // Act 2: a second parameter with the same symbol in another case gives 409 E-RCP-059 on the field.
      await page.goto(`${version}/parameters/new?unit=U1`);
      await fillParameterForm(page, 'LIMIT', SYMBOL_OTHER_CASE);
      const refused = page.waitForResponse(
        (response) => response.request().method() === 'POST' && !(response.request().postData() ?? '').includes('fields=1'),
      );
      await page.locator('#parameter-add-submit').click();
      expect((await refused).status(), 'the duplicate symbol answers 409').toBe(409);
      await expect(page.locator('#error-panel')).toContainText(DUPLICATE_SYMBOL_CODE);
      await expect(page.locator('#plc_symbol-error')).toContainText(DUPLICATE_SYMBOL_CODE);
      await expect(page.locator('#parameter-new-form [name="plc_symbol"]')).toHaveValue(SYMBOL_OTHER_CASE);

      // Assert: the draft table holds SPEED with its symbol and holds no row of the refused parameter.
      await page.goto(version);
      await expect(page.locator('tr', { hasText: 'SPEED' })).toContainText(SYMBOL);
      await expect(page.locator('tr', { hasText: 'LIMIT' })).toHaveCount(0);

      // Act 3: the Administrator approves the version. The engineer edited it, so the check of I16 passes.
      const approvePath = `${version}/approve`;
      const approveForm = await (await adminContext.request.get(approvePath)).text();
      const rowVersion = ROW_VERSION_PATTERN.exec(approveForm)?.[1];
      if (!rowVersion) {
        throw new Error(`The test found no row_version on ${approvePath}.`);
      }
      const approved = await postForm(adminContext, approvePath, { row_version: rowVersion, allow_outdated: 'false' });
      expect(approved.status(), 'the approve form answers 200 with the version page').toBe(200);

      // Assert: the table of the approved version shows the symbol.
      const adminPage = await adminContext.newPage();
      await adminPage.goto(version);
      await expect(adminPage.locator('tr', { hasText: 'SPEED' })).toContainText(SYMBOL);
    } finally {
      await engineerContext.close();
      await adminContext.close();
    }
  });
});
