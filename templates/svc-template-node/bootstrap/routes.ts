// Route table: /health, the JSON controller and /static. Add a handler in
// src/controllers and register it here.
import { readFile } from "node:fs/promises";
import path from "node:path";
import type { IncomingMessage, ServerResponse } from "node:http";

import { health } from "../src/controllers/health";
import { index } from "../src/controllers/index";

const STATIC_ROOT = path.resolve("static");
const CONTENT_TYPES: Record<string, string> = {
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".gif": "image/gif",
  ".webp": "image/webp",
  ".ico": "image/x-icon",
};

/** Build the request handler. */
export function routes(): (req: IncomingMessage, res: ServerResponse) => Promise<void> {
  return async (req, res) => {
    const url = req.url ?? "/";
    if (url === "/health") {
      health(res);
      return;
    }
    if (url === "/") {
      index(res);
      return;
    }
    if (url.startsWith("/static/") && (await staticFile(url, res))) {
      return;
    }
    res.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });
    res.end("not found");
  };
}

/** Serve one file from static/, refusing paths outside it. */
async function staticFile(url: string, res: ServerResponse): Promise<boolean> {
  const target = path.resolve(STATIC_ROOT, `.${url.slice("/static".length)}`);
  if (target !== STATIC_ROOT && !target.startsWith(STATIC_ROOT + path.sep)) return false;
  try {
    const body = await readFile(target);
    const type = CONTENT_TYPES[path.extname(target).toLowerCase()] ?? "application/octet-stream";
    res.writeHead(200, { "Content-Type": type });
    res.end(body);
    return true;
  } catch {
    return false;
  }
}
