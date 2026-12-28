import { ConfigError, ipAddress, port, setting } from "./env";

export const LOG_LEVELS = ["error", "warn", "info", "debug", "trace"] as const;
export type LogLevel = (typeof LOG_LEVELS)[number];

export interface App {
  bindAddr: string;
  port: number;
  logLevel: LogLevel;
}

/** Read BIND_ADDR, PORT and LOG_LEVEL. */
export function loadApp(): App {
  const bindAddr = ipAddress("BIND_ADDR", "0.0.0.0");
  const appPort = port("PORT", 3000);
  const logLevel = (setting("LOG_LEVEL") ?? "info").toLowerCase();
  if (!LOG_LEVELS.includes(logLevel as LogLevel)) {
    throw new ConfigError(
      `LOG_LEVEL must be error, warn, info, debug, or trace, got "${logLevel}"`,
    );
  }
  return { bindAddr, port: appPort, logLevel: logLevel as LogLevel };
}
