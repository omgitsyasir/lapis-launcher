// `just docs-check`: diff the code surface (commands, events, adapter methods) against
// docs/reference headings. Exit 1 on any missing, stale or duplicate entry.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import {
  apiMethods,
  commandNames,
  diffNames,
  docNames,
  eventChannels,
  stripComments,
  unionVariants,
  type Diff,
} from './surface.ts';

const UNIONS = [
  { type: 'EngineEvent', file: 'src/lib/engine-event-types.ts', channelFile: 'src-tauri/src/events.rs' },
  { type: 'P2pEvent', file: 'src/lib/p2p-types.ts', channelFile: 'src-tauri/src/p2p/mod.rs' },
];

function walk(dir: string, keep: (path: string) => boolean): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    if (statSync(full).isDirectory()) out.push(...walk(full, keep));
    else if (keep(full)) out.push(full);
  }
  return out;
}

const read = (root: string, path: string): string => readFileSync(join(root, path), 'utf8');
const readAll = (files: string[]): string[] => files.map((f) => readFileSync(f, 'utf8'));
const norm = (p: string): string => p.replace(/\\/g, '/');

/** Names enumerated from code, per kind. */
export function codeSurface(root: string): Record<string, string[]> {
  const rust = walk(join(root, 'src-tauri/src'), (p) => p.endsWith('.rs') && !/_tests?\.rs$/.test(p));
  const rustSrc = readAll(rust);
  const commands = rustSrc.flatMap((s) => commandNames(stripComments(s)));
  const libTs = readAll(walk(join(root, 'src/lib'), (p) => p.endsWith('.ts') && !norm(p).includes('/adapter/')));
  const adapter = apiMethods('LapisApi', libTs);
  const events: string[] = [];
  for (const u of UNIONS) {
    const channel = eventChannels(read(root, u.channelFile))[0];
    if (!channel) continue;
    events.push(channel, ...unionVariants(read(root, u.file), u.type).map((v) => `${channel}.${v}`));
  }
  return { commands, adapter, events };
}

/** Names documented, per kind; each kind is its own namespace. */
export function docSurface(root: string): Record<string, string[]> {
  const md = (dir: string): string[] =>
    walk(join(root, dir), (p) => p.endsWith('.md')).flatMap((f) => docNames(readFileSync(f, 'utf8')));
  return {
    commands: md('docs/reference/commands'),
    adapter: md('docs/reference/adapter'),
    events: docNames(read(root, 'docs/reference/events.md')),
  };
}

export function runCheck(root: string): { diffs: Record<string, Diff>; counts: Record<string, number> } {
  const code = codeSurface(root);
  const docs = docSurface(root);
  const diffs: Record<string, Diff> = {};
  const counts: Record<string, number> = {};
  for (const kind of Object.keys(code)) {
    diffs[kind] = diffNames(code[kind], docs[kind]);
    counts[kind] = new Set(code[kind]).size;
  }
  return { diffs, counts };
}

export function main(root: string): number {
  const { diffs, counts } = runCheck(root);
  let bad = 0;
  for (const [kind, d] of Object.entries(diffs)) {
    const groups: [string, string[]][] = [
      ['missing from docs', d.missing],
      ['stale (no such item in code)', d.stale],
      ['documented twice', d.duplicate],
    ];
    for (const [label, names] of groups) {
      if (names.length === 0) continue;
      bad += names.length;
      console.error(`${kind}: ${label}`);
      names.forEach((n) => console.error(`  - ${n}`));
    }
  }
  if (bad > 0) {
    console.error(`docs-check failed: ${bad} finding(s). See docs/reference/README.md.`);
    return 1;
  }
  const summary = Object.entries(counts).map(([k, n]) => `${n} ${k}`).join(', ');
  console.log(`docs-check ok: ${summary} documented.`);
  return 0;
}

const entry = process.argv[1] ? norm(process.argv[1]) : '';
if (import.meta.url.endsWith(entry.split('/').slice(-3).join('/'))) {
  const root = join(import.meta.dirname, '..', '..');
  process.exitCode = main(relative(process.cwd(), root) || '.');
}
