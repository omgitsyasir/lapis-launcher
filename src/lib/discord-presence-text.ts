// A game's Steam `#token` status text, resolved the way `lapis-discord` does (its
// `docs/reference/lapis-discord/presence-text.md`, rules 1 to 5, v0.1.0-beta.4). Pure: no DOM.
// Every string comes from a provider or a game and is plain display text, never markup.

import type { PresenceTextDto, UnresolvedPolicy } from './discord-types';

/** The table a resolve reads: the part of `PresenceTextDto` that matters. */
export type PresenceTables = Pick<PresenceTextDto, 'format' | 'tokens'> & {
  fallback?: { tokens: Record<string, string> } | null;
};

export type RichPresence = Record<string, string>;

export interface StatusOptions {
  /** `none` shows no status at all; anything else (`statusOnly`) allows it. */
  steamFields?: string;
  unresolved: UnresolvedPolicy;
  fallbackText: string;
}

const FORMAT = 'steam-rich-presence';
const MAX_DEPTH = 8;
const DISPLAY_KEY = 'steam_display';
const KEY = /^[A-Za-z0-9_]+$/;
const ENCODER = new TextEncoder();

/** Order of the UTF-8 bytes of two strings. */
export function byteCompare(a: string, b: string): number {
  const x = ENCODER.encode(a);
  const y = ENCODER.encode(b);
  const common = Math.min(x.length, y.length);
  for (let at = 0; at < common; at += 1) {
    if (x[at] !== y[at]) return x[at]! - y[at]!;
  }
  return x.length - y.length;
}

/** A token name as compared: trimmed, without leading `#`, trimmed again, Unicode-lowercased. */
const normalise = (name: string): string => name.trim().replace(/^#+/, '').trim().toLowerCase();

const asciiLower = (text: string): string => text.replace(/[A-Z]/g, (c) => c.toLowerCase());

/** Table entries by normalised name. Names that normalise alike collapse: the last one in
 *  byte-sorted order of the original names wins, whatever the order they came in. */
function indexOf(tokens: Record<string, string>): Map<string, string> {
  const index = new Map<string, string>();
  for (const original of Object.keys(tokens).sort(byteCompare)) {
    const text = tokens[original];
    const name = normalise(original);
    if (name !== '' && typeof text === 'string') index.set(name, text);
  }
  return index;
}

/** A rich presence value: the exact key first, then the keys that differ only in ASCII case,
 *  the first of those in byte-sorted order. */
function richValue(rich: RichPresence, key: string): string | null {
  if (Object.hasOwn(rich, key)) return rich[key] ?? null;
  const wanted = asciiLower(key);
  const found = Object.keys(rich).filter((k) => asciiLower(k) === wanted).sort(byteCompare)[0];
  return found === undefined ? null : (rich[found] ?? null);
}

const UNRESOLVED = null;

/** `%key%` filled in. A span is a key only when it holds `[A-Za-z0-9_]+`; `%%` is `%`; any
 *  other `%` is literal and scanning goes on right after it. `null`: a key is missing. */
function fillKeys(text: string, rich: RichPresence): string | null {
  let out = '';
  let at = 0;
  while (at < text.length) {
    const open = text.indexOf('%', at);
    if (open < 0) break;
    out += text.slice(at, open);
    const close = text.indexOf('%', open + 1);
    const inside = close < 0 ? '' : text.slice(open + 1, close);
    if (close >= 0 && inside === '') {
      out += '%';
      at = close + 1;
    } else if (close >= 0 && KEY.test(inside)) {
      const value = richValue(rich, inside);
      if (value === null) return UNRESOLVED;
      out += value;
      at = close + 1;
    } else {
      out += '%';
      at = open + 1;
    }
  }
  return out + text.slice(at);
}

class Resolver {
  readonly rich: RichPresence;
  readonly language: Map<string, string>;
  readonly fallback: Map<string, string>;

  constructor(rich: RichPresence, tables: PresenceTables) {
    this.rich = rich;
    this.language = indexOf(tables.tokens);
    this.fallback = indexOf(tables.fallback?.tokens ?? {});
  }

  /** The text of a token after `name` is normalised, or `null` when anything fails. */
  token(name: string, depth: number, path: string[]): string | null {
    if (name === '' || depth > MAX_DEPTH || path.includes(name)) return UNRESOLVED;
    const text = this.language.get(name) ?? this.fallback.get(name);
    // An empty text is still found: it adds nothing, so `A{#Empty}B` gives `AB`, and the fallback
    // table is not tried. Only a final status that is empty after trimming is unresolved.
    if (text === undefined) return UNRESOLVED;
    return this.expand(text, depth, [...path, name]);
  }

  /** A token's text: `{...}` segments are token names (keys filled in first), the pieces
   *  between them have their keys filled in; values are never expanded again. */
  expand(text: string, depth: number, path: string[]): string | null {
    let out = '';
    let at = 0;
    while (at < text.length) {
      const open = text.indexOf('{', at);
      if (open < 0) break;
      const literal = fillKeys(text.slice(at, open), this.rich);
      if (literal === null) return UNRESOLVED;
      const close = text.indexOf('}', open + 1);
      if (close < 0) return UNRESOLVED;
      const named = fillKeys(text.slice(open + 1, close), this.rich);
      if (named === null) return UNRESOLVED;
      const inner = this.token(normalise(named), depth + 1, path);
      if (inner === null) return UNRESOLVED;
      out += literal + inner;
      at = close + 1;
    }
    const rest = fillKeys(text.slice(at), this.rich);
    return rest === null ? UNRESOLVED : out + rest;
  }
}

/** The text of a `steam_display` value (`#Status_Lobby`), trimmed; `null` when it does not
 *  resolve, is empty, or there is no table (`null`, or a format other than
 *  `steam-rich-presence`, compared exactly). `rich` supplies the `%key%` values. */
export function resolveDisplay(
  display: string,
  rich: RichPresence,
  tables: PresenceTables | null,
): string | null {
  if (!tables || tables.format !== FORMAT) return null;
  const text = new Resolver(rich, tables).token(normalise(display), 1, []);
  return text === null ? null : text.trim() || null;
}

/** What a game's status line shows (rule 3): the resolved `steam_display`, else the plain
 *  `status` key, else per `unresolved`. `null` is no status. */
export function statusText(
  rich: RichPresence,
  tables: PresenceTables | null,
  options: StatusOptions,
): string | null {
  if (options.steamFields === 'none') return null;
  const display = richValue(rich, DISPLAY_KEY);
  if (display === null) return (richValue(rich, 'status') ?? '').trim() || null;
  const text = resolveDisplay(display, rich, tables);
  if (text !== null) return text;
  if (options.unresolved === 'fallback') return options.fallbackText.trim() || null;
  return options.unresolved === 'raw' ? display.trim() || null : null;
}
