import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hookProblem, MAX_SCRIPT_BYTES } from '../../src/lib/script-check.ts';
import {
  hookDraftFrom, hookDraftProblem, hookFromDraft, parseTimeout, reportSummary, scriptsDraftFrom,
  scriptsFromDraft,
} from '../../src/lib/script-draft.ts';
import { pickBlock } from '../../src/lib/metadata-match.ts';
import type { ScriptHook, ScriptReport } from '../../src/lib/script-types.ts';
import type { Candidate } from '../../src/lib/search-types.ts';

const hook = (over: Partial<ScriptHook> = {}): ScriptHook => ({
  path: '', arguments: [], timeoutSeconds: null, continueOnError: false,
  script: null, shell: null, runGlobal: true, ...over,
});

test('hook drafts round trip', () => {
  const inline = hook({ script: 'echo hi', shell: 'cmd', timeoutSeconds: 30, continueOnError: true, runGlobal: false });
  assert.deepEqual(hookFromDraft(hookDraftFrom(inline)), inline);
  assert.equal(hookDraftFrom(inline).mode, 'inline');
  const file = hook({ path: 'C:\\Tools\\a.ps1', arguments: ['-x'], timeoutSeconds: 5 });
  assert.deepEqual(hookFromDraft(hookDraftFrom(file)), file);
  assert.equal(hookDraftFrom(file).mode, 'file');
  const none = hookDraftFrom(null);
  assert.equal(none.mode, 'none');
  assert.equal(hookFromDraft(none), null);
});

test('mode none: runGlobal decides between null and an empty suppressing hook', () => {
  const off = { ...hookDraftFrom(null), runGlobal: false };
  assert.deepEqual(hookFromDraft(off), hook({ runGlobal: false }));
  assert.equal(hookFromDraft({ ...off, runGlobal: true }), null);
  assert.equal(hookDraftFrom(hook({ runGlobal: false })).mode, 'none');
});

test('scripts drafts', () => {
  const empty = scriptsDraftFrom(undefined);
  assert.deepEqual([empty.preLaunch.mode, empty.postLaunch.mode, empty.postExit.mode], ['none', 'none', 'none']);
  assert.deepEqual(scriptsFromDraft(empty), { preLaunch: null, postLaunch: null, postExit: null });
});

test('parseTimeout', () => {
  assert.equal(parseTimeout(''), null);
  assert.equal(parseTimeout('30'), 30);
  for (const bad of ['0', '601', '1.5', 'abc']) assert.equal(parseTimeout(bad), 'invalid');
});

test('hookProblem', () => {
  assert.equal(hookProblem(hook({ script: 'echo hi' })), null);
  assert.equal(hookProblem(hook({ path: 'C:\\a.ps1' })), null);
  assert.equal(hookProblem(hook({ path: '/opt/a.sh' })), null);
  assert.match(hookProblem(hook({ path: 'a.ps1' })) ?? '', /absolute/);
  assert.ok(hookProblem(hook({ script: 'x', path: 'C:\\a.ps1' })));
  assert.ok(hookProblem(hook({ script: '   ' })));
  assert.ok(hookProblem(hook({ script: 'a'.repeat(MAX_SCRIPT_BYTES + 1) })));
  assert.equal(hookProblem(hook({ script: 'a'.repeat(MAX_SCRIPT_BYTES) })), null);
  assert.ok(hookProblem(hook({ script: 'é'.repeat(MAX_SCRIPT_BYTES / 2 + 1) })));
  assert.ok(hookProblem(hook({ script: 'a\0b' })));
  for (const timeoutSeconds of [0, 601, 1.5]) assert.ok(hookProblem(hook({ script: 'x', timeoutSeconds })));
  assert.equal(hookProblem(hook({ script: 'x', timeoutSeconds: 600 })), null);
});

test('hookDraftProblem', () => {
  const base = hookDraftFrom(null);
  assert.equal(hookDraftProblem(base), null);
  assert.equal(hookDraftProblem({ ...base, mode: 'inline', text: ' ' }), 'Write the script, or turn the hook off.');
  assert.equal(hookDraftProblem({ ...base, mode: 'file', path: '' }), 'Choose a file, or turn the hook off.');
  assert.match(hookDraftProblem({ ...base, mode: 'file', path: 'rel.ps1' }) ?? '', /absolute/);
  assert.equal(hookDraftProblem({ ...base, mode: 'inline', text: 'x' }), null);
  assert.equal(
    hookDraftProblem({ ...base, mode: 'inline', text: 'x', timeout: '0' }),
    'The timeout must be a whole number from 1 to 600 seconds.',
  );
  // A bad timeout still reaches the engine as written, so it can refuse the save.
  assert.equal(hookFromDraft({ ...base, mode: 'inline', text: 'x', timeout: '0' })?.timeoutSeconds, 0);
  for (const timeout of ['0x10', '1e1', '5.0', '+5']) {
    assert.equal(hookFromDraft({ ...base, mode: 'inline', text: 'x', timeout })?.timeoutSeconds, 0);
  }
  assert.equal(hookFromDraft({ ...base, mode: 'inline', text: 'x', timeout: '900' })?.timeoutSeconds, 900);
});

test('reportSummary', () => {
  const report = (over: Partial<ScriptReport>): ScriptReport => ({
    hook: 'preLaunch', exitCode: 0, timedOut: false, durationMs: 42, stdoutTail: '', stderrTail: '', ...over,
  });
  assert.equal(reportSummary(report({})), 'Exit code 0 in 42 ms');
  assert.equal(reportSummary(report({ exitCode: null, timedOut: true, durationMs: 1500 })), 'Timed out after 1.5 s');
  assert.equal(reportSummary(report({ exitCode: null, durationMs: 10 })), 'Ended without an exit code in 10 ms');
});

test('pickBlock', () => {
  const candidate = (inLibrary: string | null): Candidate => ({
    canonicalId: 'steam:1', title: 'T', releaseYear: null, tags: [], artwork: {}, shortDescription: null, inLibrary,
  });
  assert.equal(pickBlock(candidate('g1'), 'g1'), null);
  assert.equal(pickBlock(candidate('g2'), 'g1'), 'Already in your library');
  assert.equal(pickBlock(candidate(null), 'g1'), null);
});
