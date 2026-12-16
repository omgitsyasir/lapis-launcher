// Rows the person has not finished (a rule with no tag, a custom button with no link) stay on
// screen with a hint but are not saved. Pure.

import type { ButtonChoice, DiscordSettings, PrivacyRule } from './discord-types';

export const ruleNeeds = (rule: PrivacyRule): string | null => (rule.value.trim() ? null : 'Needs a value');

export function buttonNeeds(choice: ButtonChoice): string | null {
  if (choice.kind !== 'custom') return null;
  if (!choice.label?.trim()) return 'Needs a label';
  return /^https?:\/\/\S+/i.test(choice.url?.trim() ?? '') ? null : 'Needs a link starting with https://';
}

/** The rules worth saving: the finished ones. */
export const savedRules = (rules: PrivacyRule[]): PrivacyRule[] => rules.filter((rule) => ruleNeeds(rule) === null);

/** The buttons worth saving: an unfinished custom button is saved as "none". */
export const savedButtons = (buttons: DiscordSettings['buttons']): DiscordSettings['buttons'] => [
  buttonNeeds(buttons[0]) ? { kind: 'none' } : buttons[0],
  buttonNeeds(buttons[1]) ? { kind: 'none' } : buttons[1],
];
