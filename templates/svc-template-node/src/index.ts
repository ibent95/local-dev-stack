// Native Node web tech: the built-in `http` module (no framework).
// Wiring lives in src/commands/serve.ts.
import { ConfigError } from "../config";
import { run } from "./commands/serve";

try {
  run();
} catch (error: unknown) {
  const message = error instanceof Error ? error.message : String(error);
  console.error(error instanceof ConfigError ? `config: ${message}` : message);
  process.exit(1);
}
