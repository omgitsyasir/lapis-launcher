import assert from 'node:assert/strict';
import { test } from 'node:test';
import { buttonNeeds, ruleNeeds, savedButtons, savedRules } from '../../src/lib/discord-complete.ts';

test('a rule with no value is not saved', () => {
  const rules = [
    { kind: 'tag' as const, value: '', privacy: 'off' as const },
    { kind: 'tag' as const, value: ' ', privacy: 'off' as const },
    { kind: 'tag' as const, value: 'Horror', privacy: 'off' as const },
  ];
  assert.equal(ruleNeeds(rules[0]), 'Needs a value');
  assert.deepEqual(savedRules(rules), [rules[2]]);
});

test('a custom button needs a label and an http(s) link, or it is saved as none', () => {
  assert.equal(buttonNeeds({ kind: 'store' }), null);
  assert.equal(buttonNeeds({ kind: 'custom', label: 'Join', url: '' }), 'Needs a link starting with https://');
  assert.equal(buttonNeeds({ kind: 'custom', label: '', url: 'https://a.b' }), 'Needs a label');
  assert.equal(buttonNeeds({ kind: 'custom', label: 'Join', url: 'javascript:1' }), 'Needs a link starting with https://');
  const done = { kind: 'custom' as const, label: 'Join', url: 'https://a.b' };
  assert.deepEqual(savedButtons([done, { kind: 'custom', label: 'x', url: '' }]), [done, { kind: 'none' }]);
});
