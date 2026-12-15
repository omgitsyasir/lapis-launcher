import assert from 'node:assert/strict';
import { test } from 'node:test';
import {
  argsProblem, canAdvance, isPastCommit, nextStep, prevStep, visibleSteps, type StepDraft,
} from '../../src/lib/wizard-steps.ts';

const none = { achievementSources: false, configPaths: false };
const draft = (over: Partial<StepDraft> = {}): StepDraft => ({
  installDir: 'C:\\Games\\X', title: 'X', exe: { kind: 'candidate', path: 'x.exe' }, args: '', ...over,
});

test('add mode shows the full list, no pending steps without features', () => {
  assert.deepEqual(visibleSteps('add', { hasInstallDir: false, features: none }), [
    'folder', 'detect', 'play', 'match', 'add', 'saves', 'review',
  ]);
});

test('feature flags add their step between saves and review', () => {
  const steps = (achievementSources: boolean, configPaths: boolean) =>
    visibleSteps('add', { hasInstallDir: false, features: { achievementSources, configPaths } });
  assert.deepEqual(steps(true, false).slice(5), ['saves', 'achievements', 'review']);
  assert.deepEqual(steps(false, true).slice(5), ['saves', 'configs', 'review']);
  assert.deepEqual(steps(true, true).slice(5), ['saves', 'achievements', 'configs', 'review']);
});

test('existing mode drops match and add, and folder when there is an install dir', () => {
  assert.deepEqual(visibleSteps('existing', { hasInstallDir: true, features: none }), [
    'detect', 'play', 'saves', 'review',
  ]);
  assert.deepEqual(visibleSteps('existing', { hasInstallDir: false, features: none }), [
    'folder', 'detect', 'play', 'saves', 'review',
  ]);
  // hasInstallDir never removes Folder in add mode.
  assert.equal(visibleSteps('add', { hasInstallDir: true, features: none })[0], 'folder');
});

test('canAdvance blocks with a reason', () => {
  assert.equal(canAdvance('folder', draft()).ok, true);
  const blank = canAdvance('folder', draft({ installDir: '  ' }));
  assert.equal(blank.ok, false);
  assert.match(!blank.ok ? blank.reason : '', /folder/i);
  const noTitle = canAdvance('folder', draft({ title: '' }));
  assert.match(!noTitle.ok ? noTitle.reason : '', /title/i);
  assert.equal(canAdvance('play', draft({ exe: null })).ok, false);
  assert.equal(canAdvance('play', draft({ exe: { kind: 'keep' } })).ok, true);
  assert.equal(canAdvance('play', draft({ args: '--mode "broken' })).ok, false);
  assert.equal(canAdvance('play', draft({ exe: { kind: 'keep' }, args: '"' })).ok, true);
  for (const step of ['detect', 'match', 'add', 'saves', 'achievements', 'configs', 'review'] as const) {
    assert.equal(canAdvance(step, draft({ installDir: '', title: '', exe: null })).ok, true, step);
  }
});

test('argsProblem accepts balanced quotes and escapes', () => {
  assert.equal(argsProblem(''), null);
  assert.equal(argsProblem('-a "b c" d'), null);
  assert.equal(argsProblem('say \\"hi'), null);
  assert.notEqual(argsProblem('"open'), null);
});

test('next and prev stop at both ends', () => {
  const steps = visibleSteps('existing', { hasInstallDir: true, features: none });
  assert.equal(prevStep(steps, 'detect'), undefined);
  assert.equal(nextStep(steps, 'detect'), 'play');
  assert.equal(prevStep(steps, 'play'), 'detect');
  assert.equal(nextStep(steps, 'review'), undefined);
});

test('Back cannot cross the Add step', () => {
  const steps = visibleSteps('add', { hasInstallDir: false, features: none });
  assert.equal(isPastCommit(steps, 'match'), false);
  assert.equal(isPastCommit(steps, 'add'), false);
  assert.equal(isPastCommit(steps, 'saves'), true);
  assert.equal(prevStep(steps, 'add'), 'match');
  assert.equal(prevStep(steps, 'saves'), undefined);
  assert.equal(prevStep(steps, 'review'), 'saves');
  const existing = visibleSteps('existing', { hasInstallDir: true, features: none });
  assert.equal(isPastCommit(existing, 'review'), false);
});
