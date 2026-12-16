// Keeps src/lib/wide-rule.ts in step with the lapis-core tag the app is built against: core
// ships its canonical too-wide list and judged cases as protocol/v1/fixtures/rules/too-wide.json
// (since v0.1.0-beta.9). The fixture is read from the crate checkout found through cargo metadata.

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  TOO_WIDE_FOLDERS, WINDOWS_ANCHORS, anchorFolder, tooWideRule,
} from '../../src/lib/wide-rule.ts';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const MANIFEST = join(ROOT, 'src-tauri', 'Cargo.toml');
const LAYOUT = 'The core layout changed: ';

interface Fixture {
  folders: string[];
  windowsAnchors: Record<string, string>;
  unixAnchors: Record<string, string>;
  cases: { path: string; workingDir?: string; include?: string[]; tooWide: boolean }[];
}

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

/** The fixture of the pinned lapis-engine crate: its repository root holds `protocol/`. */
function fixture(): Fixture {
  const engine = metadata().packages.find((pkg) => pkg.name === 'lapis-engine');
  assert.ok(engine, `${LAYOUT}no lapis-engine package in cargo metadata`);
  const file = join(dirname(engine.manifest_path), '..', '..', 'protocol', 'v1', 'fixtures', 'rules', 'too-wide.json');
  assert.ok(existsSync(file), `${LAYOUT}${file} is missing`);
  return JSON.parse(readFileSync(file, 'utf8'));
}

const FIXTURE = fixture();
const DRIFT = 'src/lib/wide-rule.ts drifted from core too-wide.json: ';

test('wide-rule.ts lists the same folders as core', () => {
  const ours = new Set(TOO_WIDE_FOLDERS);
  assert.deepEqual(
    {
      missingFromWideRuleTs: FIXTURE.folders.filter((folder) => !ours.has(folder)),
      notInCore: [...ours].filter((folder) => !FIXTURE.folders.includes(folder)),
    },
    { missingFromWideRuleTs: [], notInCore: [] },
    `${DRIFT}update TOO_WIDE_FOLDERS`,
  );
});

test('wide-rule.ts maps the anchors as core does', () => {
  assert.deepEqual({ ...WINDOWS_ANCHORS }, FIXTURE.windowsAnchors, `${DRIFT}update WINDOWS_ANCHORS`);
  for (const [anchor, folder] of Object.entries(FIXTURE.windowsAnchors)) {
    assert.equal(anchorFolder(`%${anchor.toLowerCase()}%`), folder, `${DRIFT}%${anchor}% (any case)`);
  }
  for (const [anchor, folder] of Object.entries(FIXTURE.unixAnchors)) {
    assert.equal(anchorFolder(anchor), folder, `${DRIFT}${anchor}`);
    if (anchor.startsWith('$')) {
      assert.equal(anchorFolder(`\${${anchor.slice(1)}}`), folder, `${DRIFT}\${${anchor.slice(1)}}`);
    }
  }
});

test('wide-rule.ts judges every core case as the engine does', () => {
  assert.ok(FIXTURE.cases.length > 0, `${LAYOUT}too-wide.json has no cases`);
  const wrong = FIXTURE.cases
    .filter((rule) => tooWideRule({ ...rule, include: rule.include ?? [] }) !== rule.tooWide)
    .map((rule) => `${JSON.stringify(rule)}`);
  assert.deepEqual(wrong, [], `${DRIFT}these cases are judged differently`);
});
