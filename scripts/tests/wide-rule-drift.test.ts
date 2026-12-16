// Keeps src/lib/wide-rule.ts in step with the lapis-engine crate the app is built against:
// the too-wide folder list is read from the crate's own source and compared as a set.

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { TOO_WIDE_FOLDERS } from '../../src/lib/wide-rule.ts';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const MANIFEST = join(ROOT, 'src-tauri', 'Cargo.toml');
const LAYOUT = 'The core layout changed: ';

function metadata(): { packages: { name: string; manifest_path: string }[] } {
  const base = ['metadata', '--format-version', '1', '--manifest-path', MANIFEST];
  const run = (extra: string[]) =>
    execFileSync('cargo', [...base, ...extra], { encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, stdio: ['ignore', 'pipe', 'pipe'] });
  try {
    return JSON.parse(run(['--offline']));
  } catch {
    return JSON.parse(run([]));
  }
}

/** The string entries of `const TOO_WIDE: &[&str] = &[ ... ];`, or null when it is not there. */
export function parseTooWide(source: string): string[] | null {
  const found = /const\s+TOO_WIDE\s*:\s*&\[\s*&str\s*\]\s*=\s*&\[([\s\S]*?)\]\s*;/.exec(source);
  if (!found) return null;
  const body = found[1].replace(/\/\/[^\n]*/g, '');
  return [...body.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((match) => match[1]);
}

test('the const parser reads the entries and ignores comments', () => {
  const source = 'const TOO_WIDE: &[&str] = &[\n    "",\n    "appdata", // roaming\n    "a/b",\n];';
  assert.deepEqual(parseTooWide(source), ['', 'appdata', 'a/b']);
  assert.equal(parseTooWide('const OTHER: &[&str] = &[];'), null);
});

test('wide-rule.ts lists the same folders as lapis-engine refresh_wide.rs', () => {
  const engine = metadata().packages.find((pkg) => pkg.name === 'lapis-engine');
  assert.ok(engine, `${LAYOUT}no lapis-engine package in cargo metadata`);
  const file = join(dirname(engine.manifest_path), 'src', 'refresh_wide.rs');
  assert.ok(existsSync(file), `${LAYOUT}${file} is missing`);
  const theirs = parseTooWide(readFileSync(file, 'utf8'));
  assert.ok(theirs, `${LAYOUT}no \`const TOO_WIDE: &[&str]\` array in ${file}`);
  const ours = new Set(TOO_WIDE_FOLDERS);
  const missing = theirs.filter((folder) => !ours.has(folder));
  const extra = [...ours].filter((folder) => !theirs.includes(folder));
  assert.deepEqual(
    { missingFromWideRuleTs: missing, notInCore: extra },
    { missingFromWideRuleTs: [], notInCore: [] },
    'src/lib/wide-rule.ts drifted from lapis-engine refresh_wide.rs: update TOO_WIDE_FOLDERS (and the anchor tables)',
  );
});
