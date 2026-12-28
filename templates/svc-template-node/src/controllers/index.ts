import os from "node:os";
import type { ServerResponse } from "node:http";

import { utility } from "../shared";

// Backing services on lds-network: mysql:3306 postgres:5432 redis:6379 ...
export function index(res: ServerResponse): void {
  utility().send(
    res,
    utility().ok(
      {
        service: "svc-template-node",
        message: "Hello from Node (http module)",
        hostname: os.hostname(),
      },
      "OK",
    ),
  );
}
