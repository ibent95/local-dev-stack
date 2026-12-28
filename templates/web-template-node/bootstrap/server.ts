// Bind the validated address and serve the route table.
import http from "node:http";

import type { App } from "../config";
import { configureUtility, utility } from "../src/shared";
import { routes } from "./routes";

export async function serve(app: App): Promise<void> {
  configureUtility(app.logLevel);
  const handler = await routes();
  const server = http.createServer((req, res) => {
    handler(req, res).catch((error: unknown) => {
      utility().errorLog(error instanceof Error ? error.message : String(error));
      if (!res.headersSent) res.writeHead(500, { "Content-Type": "text/plain" });
      res.end("internal error");
    });
  });

  server.listen(app.port, app.bindAddr, () => {
    utility().info(`listening on ${app.bindAddr}:${app.port} (log level ${app.logLevel})`);
  });
}
