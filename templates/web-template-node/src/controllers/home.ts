import os from "node:os";
import type { ServerResponse } from "node:http";

/** Render the page template with the container hostname. */
export function home(page: string, res: ServerResponse): void {
  const body = page.replaceAll("{{host}}", os.hostname());
  res.writeHead(200, { "Content-Type": "text/html; charset=utf-8" });
  res.end(body);
}
