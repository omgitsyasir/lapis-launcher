import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import {
  apiMethods,
  commandNames,
  diffNames,
  docNames,
  duplicates,
  eventChannels,
  unionVariants,
} from '../docs/surface.ts';
import { runCheck } from '../docs/check.ts';

test('commandNames handles attribute args, other attributes and multiline async signatures', () => {
  const rust = `
#[tauri::command]
pub fn plain(state: State<'_, X>) -> u8 { 1 }

#[tauri::command(rename_all = "camelCase")]
pub async fn renamed(
    state: State<'_, X>,
    id: String,
) -> Result<(), String> { Ok(()) }

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn private_one() {}

// #[tauri::command]
// fn commented_out() {}
fn not_a_command() {}
`;
  assert.deepEqual(commandNames(rust.replace(/\/\/[^\n]*/g, '')), ['plain', 'renamed', 'private_one']);
});

test('apiMethods resolves extends across interfaces and ignores nested members', () => {
  const a = `export interface Root extends Left, Right<T> {
    status(): Promise<number>;
    sub(handler: (e: Ev) => void): Promise<() => void>;
    cb: (x: number) => void;
    data: { inner(): void };
    value: string;
  }`;
  const b = `export interface Left { leftOne(a: string, b?: number): void; two<T>(x: T): T }
  export interface Right { rightOne(): void; }
  export interface Unused { nope(): void }`;
  assert.deepEqual(apiMethods('Root', [a, b]).sort(), ['cb', 'leftOne', 'rightOne', 'status', 'sub', 'two']);
});

test('unionVariants reads single and multi literal variants', () => {
  const ts = `export type Ev =
    | { type: 'a'; x: number }
    | { type: 'b'; nested: { type: string } }
    | { type: 'c' | 'd' };
  export type Other = { type: 'zzz' };`;
  assert.deepEqual(unionVariants(ts, 'Ev'), ['a', 'b', 'c', 'd']);
  assert.deepEqual(unionVariants(ts, 'Missing'), []);
});

test('eventChannels finds EVENT_NAME constants', () => {
  assert.deepEqual(eventChannels('pub const EVENT_NAME: &str = "engine-event";'), ['engine-event']);
});

test('docNames only accepts backticked level-3 headings; duplicates are detected', () => {
  const md = '## Section\n### `one`\ntext\n### `two`  \n### Not backticked\n#### `deep`\n### `one`\n';
  const names = docNames(md);
  assert.deepEqual(names, ['one', 'two', 'one']);
  assert.deepEqual(duplicates(names), ['one']);
});

test('diffNames reports missing, stale and duplicate entries', () => {
  const d = diffNames(['a', 'b', 'c'], ['b', 'c', 'c', 'gone']);
  assert.deepEqual(d, { missing: ['a'], stale: ['gone'], duplicate: ['c'] });
});

test('the repository docs match the code surface', () => {
  const { diffs } = runCheck(fileURLToPath(new URL('../..', import.meta.url)));
  for (const [kind, d] of Object.entries(diffs)) assert.deepEqual(d, { missing: [], stale: [], duplicate: [] }, kind);
});
