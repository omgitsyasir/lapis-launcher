import { FONTS, PRESETS, presetById, type FontId, type PresetId, type Seed } from './presets.ts';
import { SCHEME_CHOICES, type SchemeChoice } from './scheme.ts';

export interface ThemeSettings {
  /** Light, Dark, or System (follow the computer). */
  scheme: SchemeChoice;
  /** The theme each scheme remembers. */
  darkPreset: PresetId;
  lightPreset: PresetId;
  /** Keep appearance in step with the other devices through the host settings store. */
  appearanceSync: boolean;
  accentOverride: Seed | null;
  adaptArtwork: boolean;
  roundness: number;
  uiScale: number;
  fontUi: FontId;
  fontHeading: FontId;
}

const KEY = 'lapis.theme.v1';

export function defaultSettings(): ThemeSettings {
  return {
    scheme: 'dark',
    darkPreset: 'lapis-oled',
    lightPreset: 'lapis-light',
    appearanceSync: false,
    accentOverride: null,
    adaptArtwork: true,
    roundness: 8,
    uiScale: 100,
    fontUi: 'inter',
    fontHeading: 'plex',
  };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

function clampNumber(value: unknown, min: number, max: number, fallback: number): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) return fallback;
  return Math.min(max, Math.max(min, value));
}

function parseSeed(value: unknown): Seed | null {
  if (!isRecord(value)) return null;
  const { h, c } = value;
  if (typeof h !== 'number' || typeof c !== 'number') return null;
  if (!Number.isFinite(h) || !Number.isFinite(c)) return null;
  return { h: ((h % 360) + 360) % 360, c: Math.min(0.2, Math.max(0, c)) };
}

function pick<T extends string>(value: unknown, allowed: readonly { id: T }[], fallback: T): T {
  return allowed.find((item) => item.id === value)?.id ?? fallback;
}

/** `value` when it names a preset of `scheme`, else `fallback`. */
function presetOf(value: unknown, scheme: 'dark' | 'light', fallback: PresetId): PresetId {
  const id = PRESETS.find((preset) => preset.id === value)?.id;
  return id && presetById(id).scheme === scheme ? id : fallback;
}

/**
 * Reads stored or synced settings; bad values fall back to the defaults. Version 1 held a single
 * `preset`: it moves to the slot of its own scheme and that scheme becomes the choice.
 */
export function parseSettings(raw: unknown): ThemeSettings {
  const base = defaultSettings();
  if (!isRecord(raw)) return base;
  let { scheme, darkPreset, lightPreset } = base;
  if (typeof raw.scheme === 'string' && SCHEME_CHOICES.includes(raw.scheme as SchemeChoice)) {
    scheme = raw.scheme as SchemeChoice;
  }
  darkPreset = presetOf(raw.darkPreset, 'dark', darkPreset);
  lightPreset = presetOf(raw.lightPreset, 'light', lightPreset);
  const legacy = PRESETS.find((preset) => preset.id === raw.preset);
  if (legacy && raw.scheme === undefined) {
    scheme = legacy.scheme;
    if (legacy.scheme === 'dark') darkPreset = legacy.id;
    else lightPreset = legacy.id;
  }
  return {
    scheme,
    darkPreset,
    lightPreset,
    appearanceSync: typeof raw.appearanceSync === 'boolean' ? raw.appearanceSync : base.appearanceSync,
    accentOverride: parseSeed(raw.accentOverride),
    adaptArtwork: typeof raw.adaptArtwork === 'boolean' ? raw.adaptArtwork : base.adaptArtwork,
    roundness: clampNumber(raw.roundness, 0, 16, base.roundness),
    uiScale: clampNumber(raw.uiScale, 80, 130, base.uiScale),
    fontUi: pick(raw.fontUi, FONTS, base.fontUi),
    fontHeading: pick(raw.fontHeading, FONTS, base.fontHeading),
  };
}

export function loadSettings(): ThemeSettings {
  try {
    return parseSettings(JSON.parse(localStorage.getItem(KEY) ?? 'null'));
  } catch {
    return defaultSettings();
  }
}

export function saveSettings(settings: ThemeSettings): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(settings));
  } catch {
    // Storage can be full or blocked; the session keeps working without it.
  }
}
