import { extractSeed } from './extract-color';
import { defaultSettings, loadSettings, saveSettings, type ThemeSettings } from './persist';
import { PRESETS, presetById, type Seed } from './presets';

/** Unwrapped hue nearest to `from`, so transitions take the short way round. */
function nearestHue(from: number, to: number): number {
  return from + ((((to - from) % 360) + 540) % 360) - 180;
}

class ThemeStore {
  settings = $state<ThemeSettings>(loadSettings());
  artworkSeed = $state<Seed | null>(null);
  /** Reserved for Matugen / pywal / wallust palettes. */
  wallpaperPalette: null = null;

  #request = 0;
  #seedHue: number | null = null;
  #accentHue: number | null = null;

  /** Sample a cover, or clear the artwork tint with `null`. Stale loads are ignored. */
  async setArtwork(url: string | null): Promise<void> {
    const request = ++this.#request;
    const seed = url ? await extractSeed(url) : null;
    if (request === this.#request) this.artworkSeed = seed;
  }

  reset(): void {
    this.settings = defaultSettings();
  }

  cyclePreset(): void {
    const index = PRESETS.findIndex((preset) => preset.id === this.settings.preset);
    this.settings.preset = PRESETS[(index + 1) % PRESETS.length]!.id;
  }

  /** Write the effective theme to the document and persist the settings. */
  apply(): void {
    const s = this.settings;
    const preset = presetById(s.preset);
    const art = s.adaptArtwork ? this.artworkSeed : null;
    const seed = preset.neutralSurfaces ? preset.seed : (art ?? preset.seed);
    const accent = s.accentOverride ?? art ?? preset.accent;
    this.#seedHue = nearestHue(this.#seedHue ?? seed.h, seed.h);
    this.#accentHue = nearestHue(this.#accentHue ?? accent.h, accent.h);

    const root = document.documentElement;
    root.dataset.theme = preset.id;
    const properties: Record<string, string> = {
      '--seed-h': String(this.#seedHue),
      '--seed-c': String(seed.c),
      '--accent-h': String(this.#accentHue),
      '--accent-c': String(accent.c),
      '--radius-base': `${s.roundness}px`,
      '--ui-scale': String(s.uiScale / 100),
      '--font-ui': `var(--font-${s.fontUi})`,
      '--font-heading': `var(--font-${s.fontHeading})`,
    };
    for (const [name, value] of Object.entries(properties)) root.style.setProperty(name, value);
    // Neutral-surface presets keep a fixed preset-coloured glow; artwork tints only the accent.
    if (preset.neutralSurfaces) {
      root.style.setProperty('--ambient-h', String(preset.accent.h));
      root.style.setProperty('--ambient-c', String(preset.accent.c));
    } else {
      root.style.removeProperty('--ambient-h');
      root.style.removeProperty('--ambient-c');
    }
    saveSettings(s);
  }
}

export const theme = new ThemeStore();
