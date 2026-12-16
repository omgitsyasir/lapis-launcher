// The engine's `extension.invalidConfig` message as one error per field. The message reads
// `invalid config for extension '<id>': /a: reason; /b: reason` (JSON pointers), listing at
// most 20 problems and then `and N more`.

export interface ConfigProblems {
  /** By top-level property name. */
  fields: Record<string, string>;
  /** What belongs to no single field: the whole config, or the problems left out. */
  other: string[];
}

const PREFIX = /^invalid config for extension '[^']*': /;
/** Entries are joined by `; `; a reason may hold one, so only split before the next pointer. */
const SEPARATOR = /; (?=\/|and \d+ more$)/;

const unescape = (token: string) => token.replace(/~1/g, '/').replace(/~0/g, '~');

export function problemsByField(message: string): ConfigProblems {
  const result: ConfigProblems = { fields: {}, other: [] };
  for (const entry of message.replace(PREFIX, '').split(SEPARATOR)) {
    const colon = entry.indexOf(': ');
    if (!entry.startsWith('/') || colon < 0) {
      if (entry.trim()) result.other.push(entry.trim());
      continue;
    }
    const [first, ...rest] = entry.slice(1, colon).split('/');
    const reason = entry.slice(colon + 2);
    if (first === '') {
      result.other.push(reason);
      continue;
    }
    const key = unescape(first);
    const text = rest.length ? `${rest.map(unescape).join('/')}: ${reason}` : reason;
    result.fields[key] = key in result.fields ? `${result.fields[key]}; ${text}` : text;
  }
  return result;
}
