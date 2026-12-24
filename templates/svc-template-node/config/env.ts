// Shared environment readers and validators. Every function throws
// ConfigError with the variable name, so a bad value stops the process at
// startup instead of failing later.

export class ConfigError extends Error {}

/** Read `name`, treating an empty value as unset. */
export function setting(name: string): string | undefined {
  const value = process.env[name]?.trim();
  return !value ? undefined : value;
}

/** Read `name` as true/false (or 1/0). */
export function boolean(name: string, fallback: boolean): boolean {
  const value = setting(name)?.toLowerCase();
  if (value === undefined) return fallback;
  if (value === "true" || value === "1") return true;
  if (value === "false" || value === "0") return false;
  throw new ConfigError(`${name} must be true or false, got "${value}"`);
}

/** Read `name` as a TCP port. */
export function port(name: string, fallback: number): number {
  const value = setting(name);
  if (value === undefined) return fallback;
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed < 1 || parsed > 65535) {
    throw new ConfigError(`${name} must be a port from 1 to 65535, got "${value}"`);
  }
  return parsed;
}

/** Read `name` as an IPv4/IPv6 address. */
export function ipAddress(name: string, fallback: string): string {
  const value = setting(name);
  if (value === undefined) return fallback;
  const ipv4 = /^(\d{1,3}\.){3}\d{1,3}$/;
  if (!(ipv4.test(value) || value.includes(":"))) {
    throw new ConfigError(`${name} must be a valid IP address, got "${value}"`);
  }
  return value;
}

/** Read `name` as a URL with one of `schemes`; returns undefined when unset. */
export function url(name: string, schemes: string[]): string | undefined {
  const value = setting(name);
  if (value === undefined) return undefined;
  let parsed: URL;
  try {
    parsed = new URL(value);
  } catch {
    throw new ConfigError(`${name} is not a valid URL`);
  }
  const scheme = parsed.protocol.replace(/:$/, "");
  if (!schemes.includes(scheme)) {
    throw new ConfigError(`${name} must use one of: ${schemes.join(", ")}`);
  }
  return value;
}
