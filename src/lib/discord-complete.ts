// Rows the person has not finished (a rule with no tag, a custom button with no link) stay on
// screen with a hint but are not saved. Pure.

import type { ButtonChoice, DiscordSettings, PrivacyRule } from './discord-types';

export const ruleNeeds = (rule: PrivacyRule): string | null => (rule.value.trim() ? null : 'Needs a value');

/** What a custom button still needs; with its slot (0 or 1) the message names the button. */
export function buttonNeeds(choice: ButtonChoice, slot?: 0 | 1): string | null {
  if (choice.kind !== 'custom') return null;
  const who = slot === undefined ? 'Needs' : `Button ${slot + 1} needs`;
  if (!choice.label?.trim()) return `${who} a label`;
  return /^https:\/\/\S+/i.test(choice.url?.trim() ?? '') ? null : `${who} a link starting with https://`;
}

export const APPLICATION_ID_HINT = 'Use 17 to 20 digits, or leave it empty.';

/** Why an application id cannot be saved; `null` when it is empty or 17 to 20 digits. */
export const applicationIdProblem = (value: string): string | null =>
  /^(\d{17,20})?$/.test(value) ? null : APPLICATION_ID_HINT;

export const STEAM_KEY_MAX = 64;

/** The field names typed as "a, b, c": the ones that fit, and whether one was too long. */
export function parseSteamKeys(text: string): { keys: string[]; tooLong: boolean } {
  const all = text.split(',').map((key) => key.trim()).filter(Boolean);
  const keys = all.filter((key) => [...key].length <= STEAM_KEY_MAX);
  return { keys, tooLong: keys.length !== all.length };
}

/** The rules worth saving: the finished ones. */
export const savedRules = (rules: PrivacyRule[]): PrivacyRule[] => rules.filter((rule) => ruleNeeds(rule) === null);

/** The buttons worth saving: an unfinished custom button is saved as "none". */
export const savedButtons = (buttons: DiscordSettings['buttons']): DiscordSettings['buttons'] => [
  buttonNeeds(buttons[0]) ? { kind: 'none' } : buttons[0],
  buttonNeeds(buttons[1]) ? { kind: 'none' } : buttons[1],
];
