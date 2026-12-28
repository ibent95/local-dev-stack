import { url } from "./env";

// The template ships no database driver, so this module only validates the
// value; connect from bootstrap/.
export const DATABASE_SCHEMES = ["postgres", "postgresql", "mysql", "mariadb", "mongodb"];

/** Read the optional DATABASE_URL. */
export function loadDatabase(): string | undefined {
  return url("DATABASE_URL", DATABASE_SCHEMES);
}
