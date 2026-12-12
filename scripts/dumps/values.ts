// Small, forgiving readers for the dumps' loosely typed JSON.

export type Json = Record<string, unknown>;

export const record = (value: unknown): Json =>
  typeof value === 'object' && value !== null && !Array.isArray(value) ? (value as Json) : {};

/** One-item lists are dumped as a bare object, and empty ones as `'None'`. */
export function list(value: unknown): Json[] {
  const items = Array.isArray(value) ? value : [value];
  return items.filter((item): item is Json => typeof item === 'object' && item !== null);
}

/** The values of a VDF-style `{ "0": …, "1": … }` object, in key order. */
export const indexed = (value: unknown): unknown[] =>
  Object.entries(record(value))
    .sort(([a], [b]) => Number(a) - Number(b))
    .map(([, item]) => item);

export function text(value: unknown): string | null {
  if (typeof value === 'number') return String(value);
  if (typeof value !== 'string') return null;
  const trimmed = value.trim();
  return trimmed === '' || trimmed === 'None' ? null : trimmed;
}

export function num(value: unknown): number | null {
  const raw = text(value);
  const parsed = raw === null ? NaN : Number(raw);
  return Number.isFinite(parsed) ? parsed : null;
}

const ENTITIES: Record<string, string> = {
  amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ',
  ndash: '–', mdash: '—', hellip: '…', trade: '™', reg: '®', copy: '©',
};

function decode(entity: string, body: string): string {
  if (!body.startsWith('#')) return ENTITIES[body.toLowerCase()] ?? entity;
  const hex = body[1] === 'x' || body[1] === 'X';
  const code = Number.parseInt(body.slice(hex ? 2 : 1), hex ? 16 : 10);
  return code >= 0 && code <= 0x10ffff ? String.fromCodePoint(code) : entity;
}

/** Store HTML as plain text: it is only ever shown as text, never as markup. */
export function plainText(value: unknown): string | null {
  const html = text(value);
  if (html === null) return null;
  const plain = html
    .replace(/<(script|style|video)\b[\s\S]*?<\/\1\s*>/gi, '')
    .replace(/<li\b[^>]*>/gi, '\n• ')
    .replace(/<(br|\/p|\/h[1-6]|h[1-6]|\/ul|\/ol)\b[^>]*>/gi, '\n')
    .replace(/<[^>]*>/g, '')
    .replace(/&(#x?[0-9a-f]+|[a-z]+);/gi, decode)
    .replace(/[^\S\n]+/g, ' ')
    .replace(/ ?\n ?/g, '\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
  return plain === '' ? null : plain;
}
