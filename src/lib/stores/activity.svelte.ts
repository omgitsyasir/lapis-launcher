import { formatClock } from '../format';

export type LogLevel = 'info' | 'warn' | 'error';

export interface LogLine {
  id: number;
  at: string;
  level: LogLevel;
  source: string;
  message: string;
}

const LIMIT = 500;

/** The activity log, built here: the engine keeps none. */
class ActivityStore {
  lines = $state<LogLine[]>([]);
  #next = 1;

  add(level: LogLevel, source: string, message: string): void {
    this.lines.push({ id: this.#next++, at: formatClock(), level, source, message });
    if (this.lines.length > LIMIT) this.lines.splice(0, this.lines.length - LIMIT);
  }
}

export const activity = new ActivityStore();
