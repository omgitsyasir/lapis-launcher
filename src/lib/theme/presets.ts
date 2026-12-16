export interface Seed {
  h: number;
  c: number;
}

export type PresetId =
  | 'lapis-oled'
  | 'lapis'
  | 'amoled'
  | 'catppuccin'
  | 'tokyo-night'
  | 'lapis-light'
  | 'breeze';

export type Scheme = 'dark' | 'light';

export interface Preset {
  id: PresetId;
  name: string;
  scheme: Scheme;
  seed: Seed;
  accent: Seed;
  /** Artwork may tint only the accent and ambient glow; surfaces stay on the preset seed. */
  neutralSurfaces?: boolean;
}

export const PRESETS: readonly Preset[] = [
  { id: 'lapis-oled', name: 'Lapis OLED', scheme: 'dark', seed: { h: 268, c: 0.06 }, accent: { h: 272, c: 0.17 }, neutralSurfaces: true },
  { id: 'lapis', name: 'Lapis Navy', scheme: 'dark', seed: { h: 264, c: 0.08 }, accent: { h: 267, c: 0.16 } },
  { id: 'amoled', name: 'AMOLED', scheme: 'dark', seed: { h: 264, c: 0.08 }, accent: { h: 267, c: 0.16 } },
  { id: 'catppuccin', name: 'Catppuccin', scheme: 'dark', seed: { h: 285, c: 0.085 }, accent: { h: 305, c: 0.12 } },
  { id: 'tokyo-night', name: 'Tokyo Night', scheme: 'dark', seed: { h: 278, c: 0.1 }, accent: { h: 262, c: 0.13 } },
  { id: 'lapis-light', name: 'Lapis Light', scheme: 'light', seed: { h: 264, c: 0.06 }, accent: { h: 267, c: 0.16 } },
  { id: 'breeze', name: 'Breeze', scheme: 'light', seed: { h: 232, c: 0.06 }, accent: { h: 242, c: 0.14 } },
];

export interface Swatch extends Seed {
  name: string;
}

export const ACCENT_SWATCHES: readonly Swatch[] = [
  { name: 'Cobalt', h: 267, c: 0.16 },
  { name: 'Teal', h: 190, c: 0.12 },
  { name: 'Emerald', h: 150, c: 0.14 },
  { name: 'Amber', h: 75, c: 0.14 },
  { name: 'Coral', h: 35, c: 0.15 },
  { name: 'Rose', h: 5, c: 0.16 },
  { name: 'Violet', h: 310, c: 0.15 },
];

export type FontId = 'inter' | 'oxanium' | 'plex';

export const FONTS: readonly { id: FontId; name: string }[] = [
  { id: 'inter', name: 'Inter' },
  { id: 'oxanium', name: 'Oxanium' },
  { id: 'plex', name: 'IBM Plex Sans' },
];

/** The presets of one scheme, in display order. */
export const presetsOf = (scheme: Scheme): Preset[] => PRESETS.filter((preset) => preset.scheme === scheme);

export function presetById(id: PresetId): Preset {
  return PRESETS.find((preset) => preset.id === id) ?? PRESETS[0]!;
}
