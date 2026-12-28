export type LogLevel = "error" | "warn" | "info" | "debug" | "trace";

const LEVELS: Record<LogLevel, number> = {
  error: 0,
  warn: 1,
  info: 2,
  debug: 3,
  trace: 4,
};

/** Writes leveled messages to stdout (stderr for errors). */
export class LogService {
  constructor(private readonly level: LogLevel = "info") {}

  error(message: string): void {
    this.write("error", message);
  }

  warn(message: string): void {
    this.write("warn", message);
  }

  info(message: string): void {
    this.write("info", message);
  }

  debug(message: string): void {
    this.write("debug", message);
  }

  private write(level: LogLevel, message: string): void {
    if (LEVELS[level] > LEVELS[this.level]) return;
    const line = `${new Date().toISOString()} ${level.toUpperCase()} ${message}`;
    if (level === "error") console.error(line);
    else console.log(line);
  }
}
