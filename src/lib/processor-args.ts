// The argument template and output pattern rules of the executable processor, as the
// engine checks them (lapis-core exe_processor_args.rs). Pure: no Svelte or Tauri.

export const MAX_ARGS_BYTES = 4096;
export const MAX_ARGS = 64;
export const MAX_PATTERN = 256;

export const ARG_PLACEHOLDERS = ['input', 'output', 'dir', 'exeName'] as const;

export type Split = { ok: true; tokens: string[] } | { ok: false; error: string };

/** Splits a template into arguments: whitespace separates, quotes group. */
export function splitToolArgs(template: string): Split {
  if (new TextEncoder().encode(template).length > MAX_ARGS_BYTES) {
    return { ok: false, error: `The arguments are longer than ${MAX_ARGS_BYTES} bytes.` };
  }
  const tokens: string[] = [];
  let current = '';
  let inToken = false;
  const chars = [...template];
  for (let i = 0; i < chars.length; i++) {
    const c = chars[i]!;
    if (c === '"') {
      inToken = true;
      let closed = false;
      for (i++; i < chars.length; i++) {
        const d = chars[i]!;
        if (d === '\\' && (chars[i + 1] === '"' || chars[i + 1] === '\\')) {
          current += chars[++i];
        } else if (d === '"') {
          closed = true;
          break;
        } else {
          current += d;
        }
      }
      if (!closed) return { ok: false, error: 'A double quote in the arguments is not closed.' };
    } else if (c === "'") {
      inToken = true;
      const end = chars.indexOf("'", i + 1);
      if (end < 0) return { ok: false, error: 'A single quote in the arguments is not closed.' };
      current += chars.slice(i + 1, end).join('');
      i = end;
    } else if (/\s/.test(c)) {
      if (inToken) tokens.push(current);
      current = '';
      inToken = false;
    } else {
      inToken = true;
      current += c;
    }
  }
  if (inToken) tokens.push(current);
  if (tokens.length > MAX_ARGS) return { ok: false, error: `There are more than ${MAX_ARGS} arguments.` };
  return { ok: true, tokens };
}

/** Replaces `{{`, `}}` and the allowed `{name}`s with `values[name]`; an error text on a bad brace. */
function expand(text: string, values: Record<string, string>): { ok: true; text: string } | { ok: false; error: string } {
  let out = '';
  const chars = [...text];
  for (let i = 0; i < chars.length; i++) {
    const c = chars[i]!;
    if (c === '{' && chars[i + 1] === '{') {
      out += '{';
      i++;
    } else if (c === '}' && chars[i + 1] === '}') {
      out += '}';
      i++;
    } else if (c === '{') {
      const end = chars.indexOf('}', i + 1);
      if (end < 0) return { ok: false, error: "A '{' has no matching '}'; write '{{' for a literal brace." };
      const name = chars.slice(i + 1, end).join('');
      if (!Object.hasOwn(values, name)) return { ok: false, error: `unknown placeholder '{${name}}'` };
      out += values[name];
      i = end;
    } else if (c === '}') {
      return { ok: false, error: "A '}' has no matching '{'; write '}}' for a literal brace." };
    } else {
      out += c;
    }
  }
  return { ok: true, text: out };
}

const ARG_VALUES = Object.fromEntries(ARG_PLACEHOLDERS.map((name) => [name, `<${name}>`]));

/** `null` when the template is usable. */
export function checkArgs(template: string): string | null {
  const split = splitToolArgs(template);
  if (!split.ok) return split.error;
  for (const token of split.tokens) {
    const result = expand(token, ARG_VALUES);
    if (!result.ok) return result.error;
  }
  return null;
}

/** `null` when the output pattern is usable. */
export function checkOutputPattern(pattern: string): string | null {
  const length = [...pattern].length;
  if (length < 1 || length > MAX_PATTERN) return `The output pattern is 1 to ${MAX_PATTERN} characters.`;
  const result = expand(pattern, { exeName: 'game.exe' });
  if (!result.ok) return result.error;
  const path = result.text;
  if (path.includes('\\') || path.includes('\0')) {
    return 'The output pattern is a relative path with / separators.';
  }
  if (path.startsWith('/') || path[1] === ':') return 'The output pattern must be relative to the work folder.';
  if (path.split('/').some((part) => part === '' || part === '.' || part === '..')) {
    return "The output pattern can't have empty, '.' or '..' parts.";
  }
  return null;
}
