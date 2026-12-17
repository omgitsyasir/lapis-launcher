// What the Discord profile card and member-list line show for one game, from the settings.
// Mirrors what `lapis-discord` does with the same settings. Pure.

import { resolveDisplay } from './discord-presence-text.ts';
import type { PresenceTables } from './discord-presence-text.ts';
import type {
  ButtonChoice, DiscordSample, DiscordSettings, PreviewButton, PreviewImage, PreviewModel,
  PrivacyLevel, TextLine,
} from './discord-types';

const ADULT_TAGS = ['nsfw', 'adult'];
const TOKEN = /\{(title|status|achievements|playtime|session|platform|device|field:[^{}]+)\}/g;

const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

export const isAdult = (sample: DiscordSample): boolean =>
  sample.tags.some((tag) => ADULT_TAGS.includes(tag.trim().toLowerCase()));

/** The privacy level for the game, and why when something other than the default decided. */
export function privacyFor(
  settings: DiscordSettings,
  sample: DiscordSample,
): { level: PrivacyLevel; reason: string | null } {
  if (settings.hideAdult && isAdult(sample)) return { level: 'off', reason: 'Hidden: the game is tagged adult.' };
  const matched = settings.rules.find((rule) =>
    (rule.kind === 'tag' ? sample.tags : sample.collections).some((name) => same(name, rule.value)),
  );
  if (matched) {
    const reason = `Hidden by the rule for ${matched.kind} ${matched.value}.`;
    return { level: matched.privacy, reason };
  }
  return { level: settings.privacy, reason: null };
}

export function formatMinutes(minutes: number): string {
  const whole = Math.max(0, Math.floor(minutes));
  const hours = Math.floor(whole / 60);
  return hours > 0 ? `${hours}h ${whole % 60}m` : `${whole}m`;
}

/** Whole hours as text for the total-playtime line: "34 h", or "12 min" under an hour. */
export function playedText(minutes: number): string {
  const whole = Math.max(0, Math.floor(minutes));
  return whole >= 60 ? `${Math.floor(whole / 60)} h` : `${whole} min`;
}

export function formatClock(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  const pad = (n: number) => String(n).padStart(2, '0');
  const hours = Math.floor(whole / 3600);
  const rest = `${pad(Math.floor((whole % 3600) / 60))}:${pad(whole % 60)}`;
  return hours > 0 ? `${hours}:${rest}` : rest;
}

/** `{achievements}` as the extension renders it, "12/40"; `null` when the game has none (no
 *  total, 0/0, or counts that are not whole numbers). */
export function achievementsText(counts: Partial<DiscordSample['achievements']> | undefined): string | null {
  const unlocked = counts?.unlocked;
  const total = counts?.total;
  const whole = (n: unknown): n is number => typeof n === 'number' && Number.isInteger(n) && n >= 0;
  return whole(unlocked) && whole(total) && total > 0 ? `${unlocked}/${total}` : null;
}

const isToken = (value: string) => value.startsWith('#');
const STATUS_DISPLAY = 'steam_display';

/** A token's text, or `null` when the game cannot give it. `raw` is the unlocalised value;
 *  `filtered` means the Steam-fields setting keeps the game from giving it at all. */
function tokenValue(
  name: string,
  settings: DiscordSettings,
  sample: DiscordSample,
  presence: PresenceTables | null,
): { value: string | null; raw: string | null; filtered?: boolean; empty?: boolean } {
  const allowed = (key: string) =>
    settings.steamFields === 'status' ? key === 'status'
    : settings.steamFields === 'keys' ? settings.steamKeys.includes(key)
    : false;
  // Only the status (the game's `steam_display`) is a token; any other `#` is literal text.
  const unlocalised = (value: string | null, display: boolean) => {
    if (value === null || !isToken(value)) return { value, raw: null };
    const text = display ? resolveDisplay(value, { ...sample.steamFields, [STATUS_DISPLAY]: value }, presence) : null;
    return { value: text, raw: text === null ? value : null };
  };
  switch (name) {
    case 'title': return { value: sample.title, raw: null };
    case 'status':
      return allowed('status') ? unlocalised(sample.status, true) : { value: null, raw: null, filtered: true };
    case 'achievements': {
      const text = achievementsText(sample.achievements);
      return text ? { value: text, raw: null } : { value: null, raw: null, empty: true };
    }
    case 'playtime': return { value: formatMinutes(sample.playtimeMinutes), raw: null };
    case 'session': return { value: formatClock(sample.sessionSeconds), raw: null };
    case 'platform': return { value: sample.platform || null, raw: null, empty: true };
    case 'device': return { value: sample.device || null, raw: null, empty: true };
    default: {
      const key = name.slice('field:'.length);
      return allowed(key)
        ? unlocalised(sample.steamFields[key] ?? null, key.toLowerCase() === STATUS_DISPLAY)
        : { value: null, raw: null, filtered: true };
    }
  }
}

const GONE = '\u0000';
// A separator between parts: a dot or bar anywhere, a dash only with spaces around it.
const SEPARATOR = '(?:\\s*[\u00b7|]\\s*|\\s+[-\u2013\u2014]\\s+)';

/** Takes the marks of empty variables out, with the separator each one leaves behind. */
function withoutGaps(text: string): string {
  return text
    .replace(new RegExp(`${SEPARATOR}${GONE}`, 'g'), '')
    .replace(new RegExp(`${GONE}${SEPARATOR}`, 'g'), '')
    .replaceAll(GONE, '')
    .replace(/\s{2,}/g, ' ');
}

/** Fills a template. Unresolved tokens follow the policy: `hide` drops the line, `fallback`
 *  replaces the whole line with the fallback text, `raw` shows the unlocalised value (or the
 *  token itself when the game has none). A token the Steam-fields setting filters out is
 *  never shown, not even raw: it counts as missing. A variable that is merely empty (no
 *  platform, no achievements) is removed with the separator it leaves, so a line never ends
 *  in "Elden Ring - "; an unknown `{variable}` stays as written. `null` means nothing is shown. */
export function renderTemplate(
  template: string,
  settings: DiscordSettings,
  sample: DiscordSample,
  presence: PresenceTables | null = null,
): string | null {
  let missing = false;
  const filled = template.replace(TOKEN, (whole, name: string) => {
    const { value, raw, filtered, empty } = tokenValue(name, settings, sample, presence);
    if (value !== null && value !== '') return value;
    if (empty || value === '') return GONE;
    if (settings.unresolved === 'raw' && !filtered) return raw ?? whole;
    missing = true;
    return '';
  });
  if (missing) return settings.unresolved === 'fallback' ? settings.fallbackText.trim() || null : null;
  return withoutGaps(filled).trim() || null;
}

const PRESET_TEMPLATES: Record<string, string> = {
  title: '{title}',
  status: '{status}',
  achievements: '{achievements}',
  playtime: '{playtime} played',
};

function renderLine(
  line: TextLine,
  settings: DiscordSettings,
  sample: DiscordSample,
  presence: PresenceTables | null,
): string | null {
  if (line.preset === 'none') return null;
  const template = line.preset === 'custom' ? line.template : PRESET_TEMPLATES[line.preset];
  return renderTemplate(template ?? '', settings, sample, presence);
}

const LINKS = {
  store: { label: 'Store page', url: (s: DiscordSample) => s.storeUrl },
  website: { label: 'Game website', url: (s: DiscordSample) => s.websiteUrl },
  pcgamingwiki: { label: 'PCGamingWiki', url: (s: DiscordSample) => s.pcgwUrl },
} as const;

function buttonOf(choice: ButtonChoice, sample: DiscordSample): PreviewButton | null {
  if (choice.kind === 'none') return null;
  if (choice.kind === 'custom') {
    const label = choice.label?.trim();
    const url = choice.url?.trim();
    return label && url && /^https:\/\//i.test(url) ? { label, url } : null;
  }
  const link = LINKS[choice.kind];
  const url = link.url(sample);
  return url ? { label: link.label, url } : null;
}

const LARGE_URL = {
  cover: (s: DiscordSample) => s.coverUrl,
  hero: (s: DiscordSample) => s.heroUrl,
  icon: (s: DiscordSample) => s.iconUrl,
  logo: (s: DiscordSample) => s.logoUrl,
} as const;

function largeImage(
  settings: DiscordSettings,
  sample: DiscordSample,
  presence: PresenceTables | null,
  withGame: boolean,
  custom: boolean,
): PreviewImage {
  const url = withGame ? LARGE_URL[settings.largeImage](sample) : null;
  // The hover text template applies at the Full level only; otherwise it is the title.
  const hover = custom && settings.largeImageText.trim()
    ? renderTemplate(settings.largeImageText, { ...settings, unresolved: 'hide' }, sample, presence)
    : null;
  const text = withGame ? hover || sample.title : 'Lapis';
  // A game without that artwork shows the Lapis logo.
  return url ? { kind: settings.largeImage, url, text } : { kind: 'lapis', url: null, text };
}

/** `platformOnly` is Game only: the platform icon, whatever the choice, unless it is off. */
function smallImage(
  settings: DiscordSettings,
  sample: DiscordSample,
  presence: PresenceTables | null,
  platformOnly: boolean,
): PreviewImage | null {
  if (settings.smallImage === 'none') return null;
  const kind = platformOnly ? 'platform' : settings.smallImage;
  const fallback = { lapis: 'Lapis', platform: sample.platform, device: sample.device }[kind];
  const hover = !platformOnly && settings.smallImageText.trim()
    ? renderTemplate(settings.smallImageText, { ...settings, unresolved: 'hide' }, sample, presence)
    : null;
  return { kind, url: null, text: hover || fallback };
}

const hiddenModel = (reason: string): PreviewModel => ({
  hidden: reason, name: '', headline: '', memberLine: '', line1: null, line2: null, timer: null,
  largeImage: { kind: 'lapis', url: null, text: 'Lapis' }, smallImage: null, buttons: [],
  party: null, clickable: 'off',
});

/** `presence` is the game's token table (`presenceText`), `null` when it has none. */
export function previewModel(
  settings: DiscordSettings,
  sample: DiscordSample,
  presence: PresenceTables | null = null,
): PreviewModel {
  if (!settings.enabled) return hiddenModel('Discord presence is turned off.');
  const { level, reason } = privacyFor(settings, sample);
  if (level === 'off') return hiddenModel(reason ?? 'Hidden: the privacy level is Off.');

  const generic = level === 'generic';
  const full = level === 'full';
  const name = generic ? 'a game' : settings.name === 'game' ? sample.title : 'Lapis';
  // Discord shows the name already, so a line that repeats it is left out.
  const unique = (text: string | null) => (text !== null && same(text, name) ? null : text);
  const line1 = full ? unique(renderLine(settings.line1, settings, sample, presence)) : null;
  const rendered2 = full ? unique(renderLine(settings.line2, settings, sample, presence)) : null;
  // "Total playtime as text" shows no clock; it joins line 2 instead (Full only).
  const total = full && settings.timer === 'total' ? `${playedText(sample.playtimeMinutes)} played` : null;
  const line2 = total ? (rendered2 ? `${rendered2} \u00b7 ${total}` : total) : rendered2;
  const shown = settings.memberList === 'line1' ? line1 : settings.memberList === 'line2' ? line2 : null;
  const timer = settings.timer === 'session' ? `${formatClock(sample.sessionSeconds)} elapsed` : null;
  const party = full && settings.party && sample.party
    ? `Party ${sample.party.size} of ${sample.party.max}` : null;
  const buttons = full
    ? settings.buttons.map((choice) => buttonOf(choice, sample)).filter((b): b is PreviewButton => b !== null).slice(0, 2)
    : [];

  return {
    hidden: null,
    name,
    headline: `Playing ${name}`,
    memberLine: `Playing ${shown ?? name}`,
    line1,
    line2,
    timer,
    largeImage: largeImage(settings, sample, presence, !generic, full),
    smallImage: generic ? null : smallImage(settings, sample, presence, !full),
    buttons,
    party,
    clickable: full ? settings.clickable : 'off',
  };
}
