// Composition root: read config, then hand it to bootstrap.
import { loadApp, loadDatabase } from "../../config";
import { serve } from "../../bootstrap/server";

/** Validate the settings and serve the web app. */
export async function run(): Promise<void> {
  const app = loadApp();
  loadDatabase();
  await serve(app);
}
