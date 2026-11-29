import { request, type APIRequestContext, type APIResponse } from '@playwright/test';

// ADR-0227, api.md 10: the test client of an adapter. It sends HTTP Basic only and never a cookie.

/** The adapter account that the dev server seeds for the machine `M12`. It has the dev password. */
export const ADAPTER_LOGIN = 'plc-m12';

/** The state that a machine reports when a load may start (api.md 10.4). */
export type ReportedState = 'ready_for_changeover' | 'running' | 'stopped' | 'fault';

/** A load request in an answer of the adapter routes (api.md 10.5). */
export interface AdapterLoadRequest {
  readonly request_id: string;
  readonly machine_code: string;
  readonly reference_number: string;
  readonly version: number;
  readonly content_sha256: string;
  readonly document: string;
}

/** The answer of the claim route (api.md 10.6). */
export interface ClaimAnswer extends AdapterLoadRequest {
  readonly result_deadline: string;
}

/** One entry result of the answer of a status report (api.md 10.4). */
export interface EntryResult {
  readonly machine_code: string;
  readonly entry_result: string | null;
  readonly pending?: AdapterLoadRequest | null;
  readonly claimed?: AdapterLoadRequest | null;
  readonly claim_lost?: string | null;
}

/** The fields of the v1 document that the test reads (api.md 6.1). */
export interface ExportDocument {
  readonly loadable: boolean;
  readonly content_sha256: string;
  readonly version: { readonly number: number; readonly status: string };
  readonly recipe: { readonly reference_number: string };
  readonly machine: { readonly code: string };
  readonly parameters: readonly unknown[];
}

/** The `Authorization` header of HTTP Basic. */
function basicHeader(login: string, password: string): string {
  return `Basic ${Buffer.from(`${login}:${password}`).toString('base64')}`;
}

/** A client of the adapter routes. It holds no cookie, so only the Basic header identifies it. */
export class AdapterClient {
  private seq = 0;

  private constructor(
    private readonly context: APIRequestContext,
    private readonly runId: string,
  ) {}

  /** Makes a client with its own run id, as an adapter does at each start. */
  static async create(baseURL: string, login: string, password: string): Promise<AdapterClient> {
    const context = await request.newContext({
      baseURL,
      extraHTTPHeaders: { Authorization: basicHeader(login, password) },
    });
    return new AdapterClient(context, crypto.randomUUID());
  }

  async dispose(): Promise<void> {
    await this.context.dispose();
  }

  /**
   * Sends one status report for one machine and returns its entry result.
   * Each sent report takes the next `seq` (api.md 10.4).
   */
  async report(code: string, state: ReportedState, claim: string | null = null): Promise<EntryResult> {
    const response = await this.context.post('/adapter/v1/reports', {
      data: {
        run_id: this.runId,
        seq: this.seq,
        machines: [{ code, state, loaded: null, claim }],
      },
    });
    this.seq += 1;
    const body = (await expectJson(response, 'the status report')) as { machines: EntryResult[] };
    const entry = body.machines[0];
    if (!entry) {
      throw new Error('The answer of the status report holds no entry result.');
    }
    return entry;
  }

  /** Claims a request. The body is the empty object (api.md 10.6). */
  async claim(requestId: string): Promise<ClaimAnswer> {
    const response = await this.context.post(`/adapter/v1/load-requests/${requestId}/claim`, { data: {} });
    return (await expectJson(response, 'the claim')) as ClaimAnswer;
  }

  /** Reads the v1 document at the path of the claim answer, with Basic only. */
  async readDocument(path: string): Promise<ExportDocument> {
    const response = await this.context.get(path);
    return (await expectJson(response, 'the read of the document')) as ExportDocument;
  }

  /** Sends the result `succeeded` with the hash of the claim (api.md 10.7). */
  async reportSucceeded(requestId: string, contentSha256: string): Promise<unknown> {
    const response = await this.context.post(`/adapter/v1/load-requests/${requestId}/result`, {
      data: { outcome: 'succeeded', content_sha256: contentSha256 },
    });
    return expectJson(response, 'the result');
  }
}

/** Returns the parsed JSON body of a `200` answer. It names the step when the status differs. */
async function expectJson(response: APIResponse, step: string): Promise<unknown> {
  const text = await response.text();
  if (response.status() !== 200) {
    throw new Error(`${step} answered ${response.status()}: ${text}`);
  }
  return JSON.parse(text) as unknown;
}
