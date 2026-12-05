import type { APIRequestContext } from '@playwright/test';

// ADR-0239 (a) and (i): a form of a machine holds the hidden field `machine_id`. A browser sends the
// id that the page held. A test that posts a form directly reads the id from the page in the same way.

/** The hidden field `machine_id` of a machine page. Every form of the page holds the same value. */
const MACHINE_ID_FIELD = /name="machine_id" value="([0-9a-f-]{36})"/;

/** Reads the `machine_id` of the machine `code` from the HTML of its page. Throws when the page holds none. */
export function machineIdFromHtml(html: string, code: string): string {
  const id = MACHINE_ID_FIELD.exec(html)?.[1];
  if (!id) {
    throw new Error(`The test found no machine_id on the page of machine ${code}.`);
  }
  return id;
}

/**
 * Reads the `machine_id` of the live machine `code` from its page.
 * The session of `api` needs the permission to see a form of the page, as the Administrator has.
 */
export async function machineIdOf(api: APIRequestContext, code: string): Promise<string> {
  const reply = await api.get(`/machines/${code}`);
  if (!reply.ok()) {
    throw new Error(`The page of machine ${code} answered ${reply.status()}.`);
  }
  return machineIdFromHtml(await reply.text(), code);
}
