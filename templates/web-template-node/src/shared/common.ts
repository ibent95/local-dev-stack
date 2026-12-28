import { randomBytes, randomUUID } from "node:crypto";

/** Small helpers shared by every handler. */
export class CommonService {
  /** Return a random version 4 UUID. */
  uuid(): string {
    return randomUUID();
  }

  /** Return `length` random hexadecimal characters. */
  randomCode(length = 16): string {
    if (!Number.isInteger(length) || length < 1) {
      throw new Error("length must be at least 1");
    }
    return randomBytes(Math.ceil(length / 2))
      .toString("hex")
      .slice(0, length);
  }
}
