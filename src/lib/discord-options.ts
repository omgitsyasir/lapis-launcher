// Labels and one-line explanations for every Discord option, the choice lists the controls
// offer, and how a value reads when it is shown as "Default: ...". Pure.

import type { DiscordKey, DiscordSettings } from './discord-types';

export type DiscordGroup = 'visibility' | 'hide' | 'rules' | 'card' | 'status' | 'imagesTimer' | 'name' | 'advanced' | 'outside';

/** Sections in screen order. */
export const GROUPS: DiscordGroup[] = ['visibility', 'hide', 'rules', 'card', 'status', 'imagesTimer', 'name', 'advanced', 'outside'];

export const GROUP_TITLES: Record<DiscordGroup, string> = {
  visibility: 'Visibility',
  hide: 'Hide automatically',
  rules: 'Rules',
  card: 'Card',
  status: 'Status text',
  imagesTimer: 'Images & timer',
  name: 'Name',
  advanced: 'Advanced',
  outside: 'Outside games',
};

export interface OptionInfo {
  label: string;
  hint: string;
  group: DiscordGroup;
  /** Only meaningful in the defaults (`defaults`) or for one game (`game`). */
  only?: 'defaults' | 'game';
}

export const OPTIONS: Record<DiscordKey, OptionInfo> = {
  enabled: { group: 'visibility', label: 'Show presence', hint: 'Show what you are playing on your Discord profile.' },
  privacy: { group: 'visibility', label: 'Privacy level', hint: 'How much a profile shows: everything, only the game, or just "Playing a game".' },
  hideAdult: { group: 'hide', label: 'Hide adult games', hint: 'Show nothing for games tagged NSFW or adult.', only: 'defaults' },
  hideUnfocused: { group: 'hide', label: 'Hide when unfocused', hint: 'Show nothing while the game is minimised or not in front.' },
  idleHideMinutes: { group: 'hide', label: 'Hide when idle', hint: 'Show nothing after this many minutes without input (at least 1).' },
  rules: { group: 'rules', label: 'Rules', hint: 'Give games with a tag or in a collection their own privacy level. The first matching rule wins.', only: 'defaults' },
  line1: { group: 'card', label: 'Line 1', hint: 'The first line under the game name. A line that repeats the name is left out.' },
  line2: { group: 'card', label: 'Line 2', hint: 'The second line under the game name.' },
  buttons: { group: 'card', label: 'Links on the card', hint: 'Up to two links. Only others see them, and a game without that link skips the button.' },
  memberList: { group: 'status', label: 'Member-list text', hint: 'What the line next to your name in a server shows.' },
  steamFields: { group: 'status', label: 'Steam fields', hint: 'Which rich presence fields a game may put in a line.' },
  steamKeys: { group: 'status', label: 'Chosen fields', hint: 'The field names a line may use, separated by commas.' },
  unresolved: { group: 'status', label: 'Unreadable text', hint: 'What to do when a line holds a #token or a value the game cannot give.' },
  fallbackText: { group: 'status', label: 'Fallback text', hint: 'Shown in place of a line that cannot be read.' },
  achievementFlashSeconds: { group: 'status', label: 'Achievement flash', hint: 'Full only. Line 2 reads "Achievement unlocked: <name>" for this many seconds. The preview does not show it.' },
  party: { group: 'status', label: 'Party size', hint: 'Show "Party 2 of 4" when the game reports one.' },
  timer: { group: 'imagesTimer', label: 'Timer', hint: 'Time since the game started, nothing, or your total playtime as text added to line 2 (Full only).' },
  largeImage: { group: 'imagesTimer', label: 'Large image', hint: 'The artwork on the card. A game without it shows the Lapis logo.' },
  smallImage: { group: 'imagesTimer', label: 'Small image', hint: 'The badge on the corner of the large image.' },
  smallImageText: { group: 'imagesTimer', label: 'Small image hover text', hint: 'Shown when someone points at the badge. Tokens work here.' },
  largeImageText: { group: 'advanced', label: 'Large image hover text', hint: 'Shown when someone points at the artwork. Tokens work here.' },
  clickable: { group: 'imagesTimer', label: 'Clickable', hint: 'Which part of the card links to the first button.' },
  name: { group: 'name', label: 'Show the game\'s name', hint: 'Discord shows "Playing <game>" or "Playing Lapis".' },
  applicationId: { group: 'advanced', label: 'Discord application id', hint: 'This game\'s own Discord application (17 to 20 digits), so its name and art come from there.', only: 'game' },
  browsing: { group: 'outside', label: 'Browsing library', hint: 'Show "Browsing library" while the launcher is idle and no game runs.', only: 'defaults' },
};

export interface Choice<T extends string> {
  value: T;
  label: string;
}

export const PRIVACY_CHOICES: Choice<DiscordSettings['privacy']>[] = [
  { value: 'full', label: 'Full' },
  { value: 'gameOnly', label: 'Game only' },
  { value: 'generic', label: 'Generic ("Playing a game")' },
  { value: 'off', label: 'Off' },
];

export const MEMBER_CHOICES: Choice<DiscordSettings['memberList']>[] = [
  { value: 'name', label: 'Game title' },
  { value: 'appName', label: 'Application name' },
  { value: 'line1', label: 'Line 1' },
  { value: 'line2', label: 'Line 2' },
];

export const PRESET_CHOICES: Choice<DiscordSettings['line1']['preset']>[] = [
  { value: 'title', label: 'Game title' },
  { value: 'status', label: 'Game status' },
  { value: 'achievements', label: 'Achievements' },
  { value: 'playtime', label: 'Playtime' },
  { value: 'none', label: 'Nothing' },
  { value: 'custom', label: 'Custom template' },
];

export const STEAM_CHOICES: Choice<DiscordSettings['steamFields']>[] = [
  { value: 'none', label: 'None' },
  { value: 'status', label: 'Status only' },
  { value: 'keys', label: 'Chosen fields' },
];

export const UNRESOLVED_CHOICES: Choice<DiscordSettings['unresolved']>[] = [
  { value: 'hide', label: 'Hide the line' },
  { value: 'fallback', label: 'Show fallback text' },
  { value: 'raw', label: 'Show it as it is' },
];

export const TIMER_CHOICES: Choice<DiscordSettings['timer']>[] = [
  { value: 'session', label: 'Session elapsed' },
  { value: 'total', label: 'Total playtime' },
  { value: 'none', label: 'None' },
];

export const LARGE_CHOICES: Choice<DiscordSettings['largeImage']>[] = [
  { value: 'cover', label: 'Cover' },
  { value: 'hero', label: 'Hero' },
  { value: 'icon', label: 'Icon' },
  { value: 'logo', label: 'Logo' },
];

export const SMALL_CHOICES: Choice<DiscordSettings['smallImage']>[] = [
  { value: 'lapis', label: 'Lapis logo' },
  { value: 'platform', label: 'Platform icon' },
  { value: 'device', label: 'Device' },
  { value: 'none', label: 'None' },
];

export const CLICKABLE_CHOICES: Choice<DiscordSettings['clickable']>[] = [
  { value: 'off', label: 'Off' },
  { value: 'title', label: 'Title' },
  { value: 'line2', label: 'Line 2' },
  { value: 'art', label: 'Artwork' },
];

export const BUTTON_CHOICES: Choice<DiscordSettings['buttons'][0]['kind']>[] = [
  { value: 'none', label: 'None' },
  { value: 'store', label: 'Store page' },
  { value: 'website', label: 'Game website' },
  { value: 'pcgamingwiki', label: 'PCGamingWiki' },
  { value: 'custom', label: 'Custom URL' },
];

export const NAME_CHOICES: Choice<DiscordSettings['name']>[] = [
  { value: 'game', label: 'The game\'s name' },
  { value: 'lapis', label: 'Lapis' },
];

/** Tokens a template may hold; the chips insert them. */
export const TOKENS = [
  '{title}', '{status}', '{field:<key>}', '{achievements}', '{playtime}', '{session}', '{platform}', '{device}',
] as const;

const nameOf = <T extends string>(choices: Choice<T>[], value: T): string =>
  choices.find((choice) => choice.value === value)?.label ?? value;

const onOff = (value: boolean) => (value ? 'On' : 'Off');
const minutesOrOff = (value: number | null, unit: string) => (value === null ? 'Off' : `${value} ${unit}`);

function lineText(line: DiscordSettings['line1']): string {
  return line.preset === 'custom' ? line.template || 'Custom template' : nameOf(PRESET_CHOICES, line.preset);
}

/** A value as one line of text, for "Default: Full". */
export function describeValue<K extends DiscordKey>(key: K, settings: DiscordSettings): string {
  switch (key) {
    case 'enabled': case 'hideAdult': case 'hideUnfocused': case 'party': case 'browsing':
      return onOff(settings[key] as boolean);
    case 'privacy': return nameOf(PRIVACY_CHOICES, settings.privacy);
    case 'rules': return settings.rules.length === 0 ? 'No rules' : `${settings.rules.length} rules`;
    case 'idleHideMinutes': return minutesOrOff(settings.idleHideMinutes, 'minutes');
    case 'memberList': return nameOf(MEMBER_CHOICES, settings.memberList);
    case 'line1': return lineText(settings.line1);
    case 'line2': return lineText(settings.line2);
    case 'steamFields': return nameOf(STEAM_CHOICES, settings.steamFields);
    case 'steamKeys': return settings.steamKeys.join(', ') || 'None';
    case 'unresolved': return nameOf(UNRESOLVED_CHOICES, settings.unresolved);
    case 'fallbackText': return settings.fallbackText || 'Nothing';
    case 'achievementFlashSeconds': return minutesOrOff(settings.achievementFlashSeconds, 'seconds');
    case 'timer': return nameOf(TIMER_CHOICES, settings.timer);
    case 'largeImage': return nameOf(LARGE_CHOICES, settings.largeImage);
    case 'smallImage': return nameOf(SMALL_CHOICES, settings.smallImage);
    case 'smallImageText': return settings.smallImageText || 'None';
    case 'largeImageText': return settings.largeImageText || 'Game title';
    case 'clickable': return nameOf(CLICKABLE_CHOICES, settings.clickable);
    case 'buttons': {
      const kinds = settings.buttons.filter((b) => b.kind !== 'none').map((b) => nameOf(BUTTON_CHOICES, b.kind));
      return kinds.join(', ') || 'None';
    }
    case 'name': return nameOf(NAME_CHOICES, settings.name);
    case 'applicationId': return settings.applicationId || 'Lapis\'s own';
  }
  return '';
}

/** The options of one group, in screen order, for the defaults or for one game. */
export function optionsOf(group: DiscordGroup, mode: 'defaults' | 'game'): DiscordKey[] {
  return (Object.keys(OPTIONS) as DiscordKey[]).filter((key) => {
    const info = OPTIONS[key];
    return info.group === group && (!info.only || info.only === mode);
  });
}
