import type { ServerResponse } from "node:http";

/** Liveness probe used by the stack healthchecks. */
export function health(res: ServerResponse): void {
  res.writeHead(200, { "Content-Type": "text/plain" });
  res.end("ok");
}
