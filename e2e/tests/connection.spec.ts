import { expect, test, type BrowserContext, type Locator, type Page } from '@playwright/test';

// ADR-0154: a Process engineer saves the PLC connection of a TwinCat3 machine with a password.
// The form of the next visit shows an empty password input and the state "password stored".
// No page holds the password text (R31, A47).

/** The seed step and the login hash passwords, so a debug build of the dev server needs time. */
const SPEC_TIMEOUT_MS = 180_000;
/** The login of the seeded Process engineer. The dev server seeds it with `E2E_PASSWORD`. */
const ENGINEER = 'engineer';
/** The browser sends this header on a same-origin form post. The CSRF layer checks it (api.md 7.3). */
const SAME_ORIGIN = 'same-origin';
/** A machine code is M and a number from 1 to 9999999. The test picks a number above this base. */
const MACHINE_NUMBER_BASE = 2_000_000;
const MACHINE_NUMBER_SPAN = 7_000_000;
/** The CSRF token sits in the `hx-headers` attribute of the body (api.md 7.3). */
const CSRF_HEADER_PATTERN = /hx-headers='\{"X-CSRF-Token":"([^"]+)"\}'/;
/** The connection values of the test. The mode Ads needs a login together with a password. */
const CONNECTION = {
  host: '192.168.10.5',
  port: '851',
  address: '192.168.10.5.1.1',
  mode: 'Ads',
  login: 'ads_user',
} as const;

test.describe.configure({ mode: 'default' });
test.setTimeout(SPEC_TIMEOUT_MS);

/** Signs in as the Process engineer through the login form and selects the language `en`. */
async function signInAsEngineer(context: BrowserContext, page: Page, password: string): Promise<void> {
  await context.addCookies([{ name: 'recipe_lang', value: 'en', domain: '127.0.0.1', path: '/' }]);
  await page.goto('/login');
  await page.locator('#login').fill(ENGINEER);
  await page.locator('#password').fill(password);
  await page.locator('form[action="/login"] button[type="submit"]').click();
  await page.waitForURL((url) => url.pathname !== '/login');
}

/** A machine that the test creates through the machine form. */
interface MachineSpec {
  readonly platform: 'TwinCat3' | 'CodesysIec' | 'S7_300' | 'S7_1500';
  /** The data block number. An S7 platform needs it, and an IEC platform refuses it (E-PLT-050, E-PLT-051). */
  readonly dbNumber?: string;
}

/** Creates a machine with the form route, as the browser does, and returns its code. */
async function createMachine(context: BrowserContext, machine: MachineSpec): Promise<string> {
  const reply = await context.request.get('/machines');
  const csrf = CSRF_HEADER_PATTERN.exec(await reply.text())?.[1];
  if (!csrf) {
    throw new Error('The test found no CSRF token. The session may have expired.');
  }
  const code = `M${MACHINE_NUMBER_BASE + Math.floor(Math.random() * MACHINE_NUMBER_SPAN)}`;
  const created = await context.request.post('/machines', {
    form: {
      code,
      name: `${machine.platform} line ${code}`,
      plc_platform: machine.platform,
      ...(machine.dbNumber ? { db_number: machine.dbNumber } : {}),
      string_encoding: 'Latin1',
      main_unit_name: 'Line',
    },
    headers: { 'X-CSRF-Token': csrf, 'Sec-Fetch-Site': SAME_ORIGIN },
    maxRedirects: 0,
  });
  expect(created.status(), 'the machine form answers 303').toBe(303);
  return code;
}

/** Creates a TwinCat3 machine with the form route and returns its code. */
function createTwinCatMachine(context: BrowserContext): Promise<string> {
  return createMachine(context, { platform: 'TwinCat3' });
}

/**
 * Waits for the page of the connection form. The link holds the `machine_id` of the machine page as a
 * query value (ADR-0239 (l)), so the test checks the path and the key of the query.
 */
async function waitForConnectionForm(page: Page, code: string): Promise<void> {
  await page.waitForURL((url) => url.pathname === `/machines/${code}/connection/edit`);
  expect(new URL(page.url()).searchParams.get('machine_id'), 'the link sends the machine_id').toMatch(
    /^[0-9a-f-]{36}$/,
  );
}

/** Opens the connection form of a machine through the link of its page and returns the form. */
async function openConnectionForm(page: Page, code: string): Promise<Locator> {
  await page.goto(`/machines/${code}`);
  await page.getByRole('link', { name: 'Edit connection' }).click();
  await waitForConnectionForm(page, code);
  return page.locator('form#connection-form');
}

/**
 * Reads the values of the options of the mode list. The test ignores the empty prompt option.
 * The assertion polls, so a missing list fails at the select and not at a later step.
 */
async function modeValues(form: Locator): Promise<string[]> {
  const mode = form.locator('select[name="comm_mode"]');
  await expect(mode, 'the form holds the mode list (task 8.6)').toBeVisible();
  const values = await mode.locator('option').evaluateAll((options) =>
    options.map((option) => (option as HTMLOptionElement).value),
  );
  return values.filter((value) => value !== '');
}

test('a Process engineer saves a TwinCat3 connection and the form shows a stored password', async ({
  page,
  context,
}) => {
  const password = process.env.E2E_PASSWORD ?? '';
  // The password of the connection is a probe text. It must not appear in any page after the save.
  const secret = `probe-${Math.random().toString(36).slice(2)}-secret`;
  await signInAsEngineer(context, page, password);
  const code = await createTwinCatMachine(context);

  await page.goto(`/machines/${code}`);
  await expect(page.getByText('The machine has no stored connection.')).toBeVisible();
  await page.getByRole('link', { name: 'Edit connection' }).click();
  await waitForConnectionForm(page, code);

  const form = page.locator('form#connection-form');
  await form.locator('[name="host"]').fill(CONNECTION.host);
  await form.locator('[name="port"]').fill(CONNECTION.port);
  await form.locator('[name="address"]').fill(CONNECTION.address);
  await form.locator('[name="comm_mode"]').selectOption(CONNECTION.mode);
  await form.locator('[name="login"]').fill(CONNECTION.login);
  await form.locator('[name="password"]').fill(secret);
  await form.locator('#connection-submit').click();
  await expect(page.locator('#toast')).toContainText(`The connection of machine ${code} is saved.`);
  await expect(page.locator('#error-panel')).toBeEmpty();

  // The next visit loads the form again. The password input is empty and the hint names the state.
  await page.goto(`/machines/${code}/connection/edit`);
  const reloaded = page.locator('form#connection-form');
  await expect(reloaded.locator('[name="host"]')).toHaveValue(CONNECTION.host);
  await expect(reloaded.locator('[name="login"]')).toHaveValue(CONNECTION.login);
  await expect(reloaded.locator('[name="password"]')).toHaveValue('');
  await expect(reloaded.locator('[name="password"]')).not.toHaveAttribute('value', /.+/);
  await expect(reloaded).toContainText('The system stores a password.');
  expect(await page.content(), 'the form page never holds the password').not.toContain(secret);

  // The machine page shows the state and never the password.
  await page.goto(`/machines/${code}`);
  const record = page.locator('#machine-connection');
  await expect(record).toContainText(CONNECTION.host);
  await expect(record).toContainText('Password stored');
  expect(await page.content(), 'the machine page never holds the password').not.toContain(secret);
  expect(await page.locator('body').innerText()).not.toContain(secret);
});

// ADR-0230: the form of every platform has a mode list. An S7 platform has the modes S7Comm and OpcUa.
// A TwinCat3 platform has Ads, OpcUa, ModbusTcp, and RestApi. The mode OpcUa needs a login and a password.

/** The mode texts of the UI. The label of OpcUa comes from the bundle, so the test accepts both forms. */
const OPC_UA_TEXT = /OPC UA|OpcUa/;
const S7_PLATFORM_MODES = ['S7Comm', 'OpcUa'];
const OPC_UA_CONNECTION = {
  host: '10.0.0.9',
  port: '4840',
  address: 'opc.tcp://10.0.0.9:4840',
  login: 'opc_user',
} as const;

for (const platform of ['S7_1500', 'S7_300'] as const) {
  test(`a Process engineer saves an ${platform} connection in the mode OpcUa`, async ({ page, context }) => {
    const password = process.env.E2E_PASSWORD ?? '';
    const secret = `probe-${Math.random().toString(36).slice(2)}-secret`;
    await signInAsEngineer(context, page, password);
    const code = await createMachine(context, { platform, dbNumber: '100' });

    const form = await openConnectionForm(page, code);
    expect(await modeValues(form), `the mode list of ${platform}`).toEqual(S7_PLATFORM_MODES);
    // An S7 form holds the fields of both modes. The mode decides which of them the server accepts.
    for (const field of ['host', 'rack', 'slot', 'port', 'address', 'login', 'password']) {
      await expect(form.locator(`[name="${field}"]`), `the field ${field}`).toHaveCount(1);
    }

    await form.locator('[name="host"]').fill(OPC_UA_CONNECTION.host);
    await form.locator('[name="port"]').fill(OPC_UA_CONNECTION.port);
    await form.locator('[name="address"]').fill(OPC_UA_CONNECTION.address);
    await form.locator('[name="comm_mode"]').selectOption('OpcUa');
    await form.locator('[name="login"]').fill(OPC_UA_CONNECTION.login);
    await form.locator('[name="password"]').fill(secret);
    await form.locator('#connection-submit').click();
    await expect(page.locator('#toast')).toContainText(`The connection of machine ${code} is saved.`);
    await expect(page.locator('#error-panel')).toBeEmpty();

    // The next visit shows the stored mode and the stored values. The password input stays empty.
    await page.goto(`/machines/${code}/connection/edit`);
    const reloaded = page.locator('form#connection-form');
    await expect(reloaded.locator('[name="comm_mode"]')).toHaveValue('OpcUa');
    await expect(reloaded.locator('[name="host"]')).toHaveValue(OPC_UA_CONNECTION.host);
    await expect(reloaded.locator('[name="port"]')).toHaveValue(OPC_UA_CONNECTION.port);
    await expect(reloaded.locator('[name="address"]')).toHaveValue(OPC_UA_CONNECTION.address);
    await expect(reloaded.locator('[name="password"]')).toHaveValue('');

    // The machine page shows the mode in the text of the UI language and never the password.
    await page.goto(`/machines/${code}`);
    const record = page.locator('#machine-connection');
    await expect(record).toContainText(OPC_UA_TEXT);
    await expect(record).toContainText(OPC_UA_CONNECTION.host);
    await expect(record).toContainText('Password stored');
    expect(await page.content(), 'the machine page never holds the password').not.toContain(secret);
  });
}

test('a Process engineer saves a TwinCat3 connection in the mode RestApi without a login', async ({
  page,
  context,
}) => {
  const restAddress = 'https://adapter.example:8443/api/v1';
  await signInAsEngineer(context, page, process.env.E2E_PASSWORD ?? '');
  const code = await createTwinCatMachine(context);

  const form = await openConnectionForm(page, code);
  expect(await modeValues(form), 'the mode list of TwinCat3').toEqual(['Ads', 'OpcUa', 'ModbusTcp', 'RestApi']);
  await form.locator('[name="host"]').fill('adapter.example');
  await form.locator('[name="port"]').fill('8443');
  await form.locator('[name="address"]').fill(restAddress);
  await form.locator('[name="comm_mode"]').selectOption('RestApi');
  await form.locator('#connection-submit').click();
  await expect(page.locator('#toast')).toContainText(`The connection of machine ${code} is saved.`);
  await expect(page.locator('#error-panel')).toBeEmpty();

  await page.goto(`/machines/${code}/connection/edit`);
  const reloaded = page.locator('form#connection-form');
  await expect(reloaded.locator('[name="comm_mode"]')).toHaveValue('RestApi');
  await expect(reloaded.locator('[name="address"]')).toHaveValue(restAddress);
  await expect(reloaded.locator('[name="login"]')).toHaveValue('');

  await page.goto(`/machines/${code}`);
  const record = page.locator('#machine-connection');
  await expect(record).toContainText(/REST API|RestApi/);
  await expect(record).toContainText(restAddress);
});

test('the form of an S7_1500 machine refuses a port in the mode S7Comm with E-PLT-028', async ({ page, context }) => {
  await signInAsEngineer(context, page, process.env.E2E_PASSWORD ?? '');
  const code = await createMachine(context, { platform: 'S7_1500', dbNumber: '100' });

  const form = await openConnectionForm(page, code);
  await expect(form.locator('select[name="comm_mode"]'), 'the form holds the mode list (task 8.6)').toBeVisible();
  await form.locator('[name="host"]').fill('10.0.0.5');
  await form.locator('[name="rack"]').fill('0');
  await form.locator('[name="slot"]').fill('1');
  await form.locator('[name="port"]').fill('4840');
  await form.locator('[name="comm_mode"]').selectOption('S7Comm');
  await form.locator('#connection-submit').click();

  // The answer puts the line under the field of the other mode and keeps the sent values (ADR-0041).
  await expect(page.locator('#port-error')).toContainText('E-PLT-028');
  await expect(page.locator('#error-panel .alert-error')).toBeVisible();
  await expect(page.locator('form#connection-form [name="port"]')).toHaveValue('4840');
  await expect(page.locator('form#connection-form [name="host"]')).toHaveValue('10.0.0.5');

  // The refusal saves nothing.
  await page.goto(`/machines/${code}`);
  await expect(page.getByText('The machine has no stored connection.')).toBeVisible();
});
