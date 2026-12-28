import type { ServerResponse } from "node:http";

import { CommonService } from "./common";
import { HttpService } from "./http";
import { LogService, type LogLevel } from "./log";
import { ResponseService, type Envelope } from "./response";

/**
 * Single entry point to the shared services - the Node counterpart of the
 * Laravel service boilerplate's `utility()` helper.
 */
export class Utility {
  readonly common = new CommonService();
  readonly response = new ResponseService();
  readonly http = new HttpService();
  readonly log: LogService;

  constructor(logLevel: LogLevel = "info") {
    this.log = new LogService(logLevel);
  }

  uuid(): string {
    return this.common.uuid();
  }

  randomCode(length?: number): string {
    return this.common.randomCode(length);
  }

  ok<T>(data: T, message?: string): Envelope<T> {
    return this.response.ok(data, message);
  }

  created<T>(data: T, message?: string): Envelope<T> {
    return this.response.created(data, message);
  }

  error(message: string, status?: number): Envelope<never> {
    return this.response.error(message, status);
  }

  send(res: ServerResponse, envelope: Envelope): void {
    this.response.send(res, envelope);
  }

  info(message: string): void {
    this.log.info(message);
  }

  warn(message: string): void {
    this.log.warn(message);
  }

  errorLog(message: string): void {
    this.log.error(message);
  }

  debug(message: string): void {
    this.log.debug(message);
  }

  get(url: string, headers?: Record<string, string>): Promise<string> {
    return this.http.get(url, headers);
  }

  postJson(
    url: string,
    body: unknown,
    headers?: Record<string, string>,
  ): Promise<string> {
    return this.http.postJson(url, body, headers);
  }
}

let current = new Utility();

/** Return the shared services configured at startup. */
export function utility(): Utility {
  return current;
}

/** Replace the shared services. Call it once from bootstrap. */
export function configureUtility(logLevel: LogLevel): void {
  current = new Utility(logLevel);
}
