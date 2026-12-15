// Pure helpers that enumerate the launcher's public surface from source text and the
// documented names from docs/reference markdown. No I/O here; check.ts feeds in file contents.

/** Strip // and block comments so commented-out code never counts. */
export function stripComments(src: string): string {
  return src.replace(/\/\*[\s\S]*?\*\//g, '').replace(/(^|[^:"'`])\/\/[^\n]*/g, '$1');
}

/** Rust fn names carrying `#[tauri::command...]` (other attributes/comments may sit between). */
export function commandNames(rust: string): string[] {
  const re =
    /#\[tauri::command[^\]]*\]\s*(?:(?:#\[[^\]]*\]|\/\/[^\n]*)\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+(\w+)/g;
  return [...rust.matchAll(re)].map((m) => m[1]);
}

/** Text between the braces that follow `start`, or null when unbalanced. */
function braceBody(src: string, start: number): string | null {
  const open = src.indexOf('{', start);
  if (open < 0) return null;
  let depth = 0;
  for (let i = open; i < src.length; i++) {
    if (src[i] === '{') depth++;
    else if (src[i] === '}' && --depth === 0) return src.slice(open + 1, i);
  }
  return null;
}

/** Parse `export interface Name ... {` into its extends list and body. */
export function parseInterface(src: string, name: string): { extends: string[]; body: string } | null {
  const clean = stripComments(src);
  const head = new RegExp(`(?:export\\s+)?interface\\s+${name}\\b([^{]*)\\{`).exec(clean);
  if (!head) return null;
  const body = braceBody(clean, head.index);
  if (body === null) return null;
  const ext = /\bextends\s+([^{]+)/.exec(head[1]);
  const parents = ext ? ext[1].split(',').map((p) => p.trim().replace(/<.*$/, '')).filter(Boolean) : [];
  return { extends: parents, body };
}

/** Keep only depth-0 text of an interface body: nested braces/parens/brackets are emptied. */
function topLevel(body: string): string {
  let out = '';
  let depth = 0;
  for (const ch of body) {
    if (ch === '(' || ch === '{' || ch === '[') {
      if (depth === 0) out += ch;
      depth++;
    } else if (ch === ')' || ch === '}' || ch === ']') {
      depth--;
      if (depth === 0) out += ch;
    } else if (depth === 0) out += ch;
  }
  return out;
}

/** Method and function-valued property names declared directly in an interface body. */
export function interfaceMembers(body: string): string[] {
  const flat = topLevel(body);
  const names = new Set<string>();
  for (const m of flat.matchAll(/(\w+)\??\s*:?\s*(?:<[^()]*>)?\s*\(\)/g)) {
    // `name: () =>` is a function property; `name(): T` a method. Both count.
    names.add(m[1]);
  }
  return [...names];
}

/** All method names of `root` and every interface it extends, resolved across `sources`. */
export function apiMethods(root: string, sources: string[]): string[] {
  const seen = new Set<string>();
  const out = new Set<string>();
  const visit = (name: string): void => {
    if (seen.has(name)) return;
    seen.add(name);
    for (const src of sources) {
      const parsed = parseInterface(src, name);
      if (!parsed) continue;
      interfaceMembers(parsed.body).forEach((m) => out.add(m));
      parsed.extends.forEach(visit);
      return;
    }
  };
  visit(root);
  return [...out];
}

/** `type: 'a'` / `type: 'a' | 'b'` literals of a union type alias, in declaration order. */
export function unionVariants(src: string, typeName: string): string[] {
  const clean = stripComments(src);
  const head = new RegExp(`type\\s+${typeName}\\s*=`).exec(clean);
  if (!head) return [];
  let depth = 0;
  let end = clean.length;
  for (let i = head.index + head[0].length; i < clean.length; i++) {
    const ch = clean[i];
    if (ch === '{') depth++;
    else if (ch === '}') depth--;
    else if (ch === ';' && depth === 0) {
      end = i;
      break;
    }
  }
  const slice = clean.slice(head.index, end);
  const out: string[] = [];
  for (const m of slice.matchAll(/\btype\s*:\s*((?:'[\w.-]+'\s*\|?\s*)+)/g)) {
    for (const lit of m[1].matchAll(/'([\w.-]+)'/g)) out.push(lit[1]);
  }
  return out;
}

/** `pub const EVENT_NAME: &str = "x";` channel names in a Rust source. */
export function eventChannels(rust: string): string[] {
  return [...rust.matchAll(/const\s+EVENT_NAME\s*:\s*&(?:'static\s+)?str\s*=\s*"([^"]+)"/g)].map((m) => m[1]);
}

/** Names documented as a level-3 heading consisting only of a backticked name. */
export function docNames(markdown: string): string[] {
  return [...markdown.matchAll(/^###\s+`([^`]+)`\s*$/gm)].map((m) => m[1]);
}

export function duplicates(names: string[]): string[] {
  const seen = new Set<string>();
  const dup = new Set<string>();
  for (const n of names) (seen.has(n) ? dup : seen).add(n);
  return [...dup];
}

export interface Diff {
  missing: string[];
  stale: string[];
  duplicate: string[];
}

/** Compare names found in code against names documented. */
export function diffNames(code: string[], docs: string[]): Diff {
  const inCode = new Set(code);
  const inDocs = new Set(docs);
  return {
    missing: [...inCode].filter((n) => !inDocs.has(n)).sort(),
    stale: [...inDocs].filter((n) => !inCode.has(n)).sort(),
    duplicate: duplicates(docs).sort(),
  };
}
