import { api, toEngineError } from '../api';
import { extractPalette } from './extract-color';
import { fromHost, hasAppearance, toHostChanges } from './host-sync';
import { defaultSettings, loadSettings, saveSettings, type ThemeSettings } from './persist';
import { presetsOf, type PresetId, type Seed } from './presets';
import { presetFor, resolveScheme, systemPrefersDark, watchSystemScheme, withPreset } from './scheme';

/** Unwrapped hue nearest to `from`, so transitions take the short way round. */
function nearestHue(from: number, to: number): number {
  return from + ((((to - from) % 360) + 540) % 360) - 180;
}

/** The two main hues of the open game's art. */
export interface ArtworkPalette {
  primary: Seed;
  secondary: Seed;
}

/** Hue offset used when the art has only one hue. */
const SECOND_HUE_SHIFT = 50;

/** The host id core keeps this launcher's synced settings under (fixed in Rust as well). */
const HOST_ID = 'lapis-launcher';

/** Why "Match my other devices" is not on: core is too old, the settings are too large to
 *  store (`settings.tooLarge`), or the call failed. */
export type SyncNote = 'needs-core' | 'too-large' | 'failed' | null;

class ThemeStore {
  settings = $state<ThemeSettings>(loadSettings());
  artworkPalette = $state<ArtworkPalette | null>(null);
  syncNote = $state<SyncNote>(null);
  systemDark = $state(systemPrefersDark());
  /** Reserved for Matugen / pywal / wallust palettes. */
  wallpaperPalette: null = null;

  #request = 0;
  #seedHue: number | null = null;
  #accentHue: number | null = null;
  #artHue1: number | null = null;
  #artHue2: number | null = null;
  #pushed = '';
  /** While the first read of the host store is out, local changes must not overwrite it. */
  #pulling = false;

  constructor() {
    watchSystemScheme((dark) => (this.systemDark = dark));
    if (this.settings.appearanceSync) void this.#pull();
  }

  /** The theme on screen: the remembered one of the scheme in force. */
  get preset() {
    return presetFor(this.settings, this.systemDark);
  }

  get scheme() {
    return resolveScheme(this.settings.scheme, this.systemDark);
  }

  /** Remember `id` for its scheme and, when that scheme is not showing, switch to it. */
  setPreset(id: PresetId): void {
    Object.assign(this.settings, withPreset(this.settings, id));
  }

  /** Reset keeps the device's sync switch and everything about Light, Dark and the themes. */
  reset(): void {
    const { appearanceSync, scheme, darkPreset, lightPreset } = this.settings;
    this.settings = { ...defaultSettings(), appearanceSync, scheme, darkPreset, lightPreset };
  }

  /** Sample a cover, or clear the artwork tint with `null`. Stale loads are ignored. */
  async setArtwork(url: string | null): Promise<void> {
    const request = ++this.#request;
    const found = url ? await extractPalette(url) : null;
    if (request !== this.#request) return;
    this.artworkPalette = found && {
      primary: found.primary,
      secondary: found.secondary ?? { h: (found.primary.h + SECOND_HUE_SHIFT) % 360, c: found.primary.c },
    };
  }

  /** Next theme of the scheme in force. */
  cyclePreset(): void {
    const list = presetsOf(this.scheme);
    const index = list.findIndex((preset) => preset.id === this.preset.id);
    const next = list[(index + 1) % list.length];
    if (next) this.setPreset(next.id);
  }

  /** Turn "Match my other devices" on or off; stays off with a note when the adapter refuses. */
  async setSync(on: boolean): Promise<void> {
    this.syncNote = null;
    if (!on) {
      this.settings.appearanceSync = false;
      return;
    }
    await this.#pull();
  }

  /** `hostSettingsChanged`: another device (or this one) changed the stored look. With sync on,
   *  it is applied; what is stored with no look in it is left alone. */
  async hostChanged(host: string): Promise<void> {
    if (host !== HOST_ID || !this.settings.appearanceSync || this.#pulling) return;
    this.#pulling = true;
    try {
      const stored = await api.hostSettings();
      if (hasAppearance(stored)) {
        this.settings = fromHost(stored, this.settings);
        this.#pushed = JSON.stringify(toHostChanges(this.settings));
      }
    } catch (error) {
      this.#refused(error);
    } finally {
      this.#pulling = false;
    }
  }

  async #pull(): Promise<void> {
    this.#pulling = true;
    try {
      const host = await api.hostSettings();
      this.settings.appearanceSync = true;
      if (hasAppearance(host)) {
        this.settings = fromHost(host, this.settings);
        this.#pushed = JSON.stringify(toHostChanges(this.settings));
      } else {
        this.#pulling = false;
        await this.#push();
      }
    } catch (error) {
      this.#refused(error);
    } finally {
      this.#pulling = false;
    }
  }

  async #push(): Promise<void> {
    if (this.#pulling) return;
    const changes = toHostChanges(this.settings);
    const json = JSON.stringify(changes);
    if (json === this.#pushed) return;
    this.#pushed = json;
    try {
      await api.setHostSettings(changes);
    } catch (error) {
      this.#pushed = '';
      this.#refused(error);
    }
  }

  #refused(error: unknown): void {
    this.settings.appearanceSync = false;
    const code = toEngineError(error).code;
    this.syncNote = code === 'lapis.needsCore' ? 'needs-core' : code === 'settings.tooLarge' ? 'too-large' : 'failed';
  }

  /** Write the effective theme to the document and persist the settings. */
  apply(): void {
    const s = this.settings;
    const preset = this.preset;
    const palette = s.adaptArtwork ? this.artworkPalette : null;
    const art = palette?.primary ?? null;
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
    if (palette) {
      this.#artHue1 = nearestHue(this.#artHue1 ?? palette.primary.h, palette.primary.h);
      this.#artHue2 = nearestHue(this.#artHue2 ?? palette.secondary.h, palette.secondary.h);
      properties['--art-h1'] = String(this.#artHue1);
      properties['--art-c1'] = String(palette.primary.c);
      properties['--art-h2'] = String(this.#artHue2);
      properties['--art-c2'] = String(palette.secondary.c);
    }
    // 0 fades the layer out (the hues stay, so it fades rather than jumps); reduced motion makes it instant.
    properties['--art-on'] = palette ? '1' : '0';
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
    if (s.appearanceSync) void this.#push();
  }
}

export const theme = new ThemeStore();
