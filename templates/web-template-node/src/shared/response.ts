import type { ServerResponse } from "node:http";

/** JSON body every API response uses. */
export interface Envelope<T = unknown> {
  data?: T;
  message: string;
  status: number;
  count?: number;
}

/** Builds and writes API envelopes. */
export class ResponseService {
  /** Build a 200 envelope. */
  ok<T>(data: T, message = "OK"): Envelope<T> {
    return { data, message, status: 200 };
  }

  /** Build a 201 envelope. */
  created<T>(data: T, message = "Created"): Envelope<T> {
    return { data, message, status: 201 };
  }

  /** Build an envelope without data. */
  error(message: string, status = 500): Envelope<never> {
    return { message, status };
  }

  /** Send the envelope as JSON with its status code. */
  send(res: ServerResponse, envelope: Envelope): void {
    const body = JSON.stringify(envelope);
    res.writeHead(envelope.status, {
      "Content-Type": "application/json; charset=utf-8",
      "Content-Length": Buffer.byteLength(body),
    });
    res.end(body);
  }
}
