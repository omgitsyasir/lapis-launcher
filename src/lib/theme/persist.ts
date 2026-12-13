import { FONTS, PRESETS, type FontId, type PresetId, type Seed } from './presets';

export interface ThemeSettings {
  preset: PresetId;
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
    preset: 'lapis-oled',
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

export function loadSettings(): ThemeSettings {
  const base = defaultSettings();
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? 'null');
    if (!isRecord(raw)) return base;
    return {
      preset: pick(raw.preset, PRESETS, base.preset),
      accentOverride: parseSeed(raw.accentOverride),
      adaptArtwork: typeof raw.adaptArtwork === 'boolean' ? raw.adaptArtwork : base.adaptArtwork,
      roundness: clampNumber(raw.roundness, 0, 16, base.roundness),
      uiScale: clampNumber(raw.uiScale, 80, 130, base.uiScale),
      fontUi: pick(raw.fontUi, FONTS, base.fontUi),
      fontHeading: pick(raw.fontHeading, FONTS, base.fontHeading),
    };
  } catch {
    return base;
  }
}

export function saveSettings(settings: ThemeSettings): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(settings));
  } catch {
    // Storage can be full or blocked; the session keeps working without it.
  }
}
