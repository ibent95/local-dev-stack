/** A small JSON-friendly HTTP client built on the global fetch. */
export class HttpService {
  constructor(private readonly timeoutMs = 10_000) {}

  /** Send a GET request and return the response body. */
  async get(url: string, headers: Record<string, string> = {}): Promise<string> {
    return this.request("GET", url, undefined, headers);
  }

  /** Send a JSON body and return the response body. */
  async postJson(
    url: string,
    body: unknown,
    headers: Record<string, string> = {},
  ): Promise<string> {
    return this.request("POST", url, JSON.stringify(body), {
      "Content-Type": "application/json",
      ...headers,
    });
  }

  private async request(
    method: string,
    url: string,
    body: string | undefined,
    headers: Record<string, string>,
  ): Promise<string> {
    const response = await fetch(url, {
      method,
      headers,
      body,
      signal: AbortSignal.timeout(this.timeoutMs),
    });
    const text = await response.text();
    if (!response.ok) {
      throw new Error(`${method} ${url} returned ${response.status}: ${text}`);
    }
    return text;
  }
}
