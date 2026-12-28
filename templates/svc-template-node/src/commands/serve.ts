// Composition root: read config, then hand it to bootstrap.
import { loadApp, loadDatabase } from "../../config";
import { serve } from "../../bootstrap/server";

/** Validate the settings and serve the API. */
export function run(): void {
  const app = loadApp();
  loadDatabase();
  serve(app);
}
