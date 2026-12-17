// Client-side checks for the Connection page. The same rules as src-tauri/src/p2p/connection_validate.rs;
// scripts/tests/fixtures/connection-entries.json is run through both so they cannot drift.

export const MAX_ENTRIES = 8;
export const MAX_ENTRY_CHARS = 300;

/** What a check returns: null when the entry is fine, else one line saying what is wrong. */
export type EntryCheck = (entry: string) => string | null;

const MB = 1_000_000;

export const relayChoices: { bytes: number; label: string }[] = [
  { bytes: MB / 2, label: '0.5 MB/s' },
  { bytes: MB, label: '1 MB/s' },
  { bytes: 2 * MB, label: '2 MB/s' },
  { bytes: 5 * MB, label: '5 MB/s' },
  { bytes: 10 * MB, label: '10 MB/s' },
  { bytes: 0, label: 'Unlimited' },
];

export function describeRelayCap(bytes: number): string {
  const found = relayChoices.find((choice) => choice.bytes === bytes);
  if (found) return found.label;
  return `${Number((bytes / MB).toFixed(2))} MB/s`;
}

/** The entry with every `token=` value hidden, so a secret is never shown. */
export function maskEntry(entry: string): string {
  // Any case: a daemon or server may echo `Token=` back in an error.
  return entry.replace(/(token=)[^&"'\s]*/gi, '$1...');
}

/** Trims, drops blanks and drops case-insensitive duplicates, keeping the first. */
export function normalizeList(list: string[]): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const raw of list) {
    const item = raw.trim();
    if (!item || seen.has(item.toLowerCase())) continue;
    seen.add(item.toLowerCase());
    out.push(item);
  }
  return out;
}

export function sameList(a: string[], b: string[]): boolean {
  const left = normalizeList(a);
  const right = normalizeList(b);
  return left.length === right.length && left.every((item, at) => item === right[at]);
}

const IPV6 = /^[0-9a-fA-F:.]+$/;

function splitHost(authority: string): { host: string; port: string | null; bracketed: boolean } | string {
  if (authority.startsWith('[')) {
    const close = authority.indexOf(']');
    if (close < 0) return 'has an unclosed [';
    const inner = authority.slice(1, close);
    if (!inner.includes(':') || !IPV6.test(inner)) return 'has an invalid IPv6 address';
    const after = authority.slice(close + 1);
    if (after === '') return { host: inner, port: null, bracketed: true };
    if (!after.startsWith(':')) return 'has text after the IPv6 address';
    return { host: inner, port: after.slice(1), bracketed: true };
  }
  const colon = authority.lastIndexOf(':');
  if (colon < 0) return { host: authority, port: null, bracketed: false };
  const host = authority.slice(0, colon);
  if (host.includes(':')) return 'has an unbracketed IPv6 address';
  return { host, port: authority.slice(colon + 1), bracketed: false };
}

function hostOk(host: string): boolean {
  return (
    host !== '' &&
    !/^[.-]|[.-]$/.test(host) &&
    !host.includes('..') &&
    /^[A-Za-z0-9._-]+$/.test(host)
  );
}

/** Checks `host[:port]`. Returns the lowercase host, or a problem. */
function authority(text: string, portRequired: boolean): { host: string } | { problem: string } {
  if (text.includes('@')) return { problem: 'must not contain a user name or password' };
  const parts = splitHost(text);
  if (typeof parts === 'string') return { problem: parts };
  if (!parts.bracketed && !hostOk(parts.host)) return { problem: 'has an invalid host name' };
  if (parts.port === null) {
    return portRequired ? { problem: 'needs a port' } : { host: parts.host.toLowerCase() };
  }
  const port = /^[0-9]+$/.test(parts.port) ? Number(parts.port) : 0;
  if (port < 1 || port > 65535) return { problem: 'has a port outside 1 to 65535' };
  return { host: parts.host.toLowerCase() };
}

const isSyncthing = (host: string) => host === 'syncthing.net' || host.endsWith('.syncthing.net');
const SYNCTHING = "uses Syncthing's public servers, which Lapis never uses";

function plain(entry: string): string | null {
  // eslint-disable-next-line no-control-regex
  return /[\s\u0000-\u001f\u007f]/.test(entry) ? 'must not contain spaces' : null;
}

function tooLong(entry: string): string | null {
  return [...entry].length > MAX_ENTRY_CHARS ? `is longer than ${MAX_ENTRY_CHARS} characters` : null;
}

function afterScheme(entry: string, scheme: string): { auth: string; tail: string } | null {
  if (!entry.startsWith(scheme)) return null;
  const rest = entry.slice(scheme.length);
  const end = rest.search(/[/?]/);
  return end < 0 ? { auth: rest, tail: '' } : { auth: rest.slice(0, end), tail: rest.slice(end) };
}

function hasId(tail: string): boolean {
  const at = tail.indexOf('?');
  if (at < 0) return false;
  return tail
    .slice(at + 1)
    .split('&')
    .some((pair) => pair.startsWith('id=') && pair.length > 3);
}

export const checkStun: EntryCheck = (entry) => {
  const early = tooLong(entry) ?? plain(entry);
  if (early) return early;
  if (/:\/\/|[/?]/.test(entry)) return 'must be host:port, with no scheme or path';
  const parsed = authority(entry, true);
  return 'problem' in parsed ? parsed.problem : null;
};

export const checkDiscovery: EntryCheck = (entry) => {
  const early = tooLong(entry) ?? plain(entry);
  if (early) return early;
  const parts = afterScheme(entry, 'https://');
  if (!parts) return 'must start with https://';
  const parsed = authority(parts.auth, false);
  if ('problem' in parsed) return parsed.problem;
  if (isSyncthing(parsed.host)) return SYNCTHING;
  if (!parts.tail.startsWith('/')) return 'needs a path, like https://host/?id=<server DeviceID>';
  return hasId(parts.tail) ? null : 'needs ?id=<server DeviceID>';
};

export const checkRelay: EntryCheck = (entry) => {
  const early = tooLong(entry) ?? plain(entry);
  if (early) return early;
  const dynamic = entry.startsWith('dynamic+https://');
  const parts = afterScheme(entry, dynamic ? 'dynamic+https://' : 'relay://');
  if (!parts) return 'must be relay://host:port/?id=<DeviceID> or dynamic+https://host';
  const parsed = authority(parts.auth, !dynamic);
  if ('problem' in parsed) return parsed.problem;
  if (isSyncthing(parsed.host)) return SYNCTHING;
  return dynamic || hasId(parts.tail) ? null : 'needs ?id=<relay DeviceID>';
};

/** The first problem in a whole list (an entry or the count), else null. */
export function listProblem(list: string[], check: EntryCheck): string | null {
  const items = normalizeList(list);
  for (const item of items) {
    const problem = check(item);
    if (problem) return `"${maskEntry(item)}" ${problem}.`;
  }
  return items.length > MAX_ENTRIES ? `At most ${MAX_ENTRIES} entries are allowed.` : null;
}

const KNOWN_OPERATORS: [string, string][] = [
  ['cloudflare.com', 'Cloudflare'],
  ['google.com', 'Google'],
  ['twilio.com', 'Twilio'],
];

/** Who runs each STUN server: a known operator by name, any other entry by its host. */
export function stunOperators(list: string[]): string[] {
  const names: string[] = [];
  for (const entry of normalizeList(list)) {
    const host = (entry.startsWith('[') ? entry.slice(1, entry.indexOf(']')) : entry.replace(/:\d*$/, '')).toLowerCase();
    const known = KNOWN_OPERATORS.find(([domain]) => host === domain || host.endsWith(`.${domain}`));
    const name = known ? known[1] : host;
    if (!names.includes(name)) names.push(name);
  }
  return names;
}

export function joinNames(names: string[]): string {
  if (names.length <= 1) return names.join('');
  return `${names.slice(0, -1).join(', ')} and ${names[names.length - 1]}`;
}
