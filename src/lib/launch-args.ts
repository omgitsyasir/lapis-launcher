// Launch arguments as the player types them: quote-aware split and the display inverse.
// Pure, so node --test can load it.

const SPACE = /\s/;

/**
 * Splits on unquoted whitespace. Double quotes group and are removed. Backslashes follow the
 * Windows rules: 2n backslashes before a quote give n backslashes and the quote toggles
 * grouping, 2n+1 give n backslashes and a literal quote; backslashes not before a quote stay
 * (Windows paths). An unclosed quote runs to the end of the text.
 */
export function parseArgs(text: string): string[] {
  const args: string[] = [];
  let current = '';
  let started = false;
  let quoted = false;
  for (let i = 0; i < text.length; i += 1) {
    const char = text[i]!;
    if (char === '\\') {
      let run = 0;
      while (text[i + run] === '\\') run += 1;
      if (text[i + run] === '"') {
        current += '\\'.repeat(Math.floor(run / 2));
        if (run % 2 === 1) current += '"';
        else quoted = !quoted;
        i += run;
      } else {
        current += '\\'.repeat(run);
        i += run - 1;
      }
      started = true;
    } else if (char === '"') {
      quoted = !quoted;
      started = true;
    } else if (!quoted && SPACE.test(char)) {
      if (started) args.push(current);
      current = '';
      started = false;
    } else {
      current += char;
      started = true;
    }
  }
  if (started) args.push(current);
  return args;
}

/** The inverse of `parseArgs`: quotes only when needed and doubles backslashes before a quote. */
export function formatArgs(args: string[]): string {
  return args
    .map((arg) => {
      if (arg !== '' && !SPACE.test(arg) && !arg.includes('"')) return arg;
      const body = arg
        .replace(/(\\*)"/g, (_, slashes: string) => `${slashes}${slashes}\\"`)
        .replace(/(\\+)$/, '$1$1');
      return `"${body}"`;
    })
    .join(' ');
}
