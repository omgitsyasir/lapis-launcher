import { api, toEngineError } from '../api';
import { defaultDiscord, defaultsPayload } from '../discord-defaults';
import { parseDiscordOverrides, parseDiscordSettings } from '../discord-parse';
import { effectiveOf } from '../effective';
import { EXAMPLE_SAMPLE, sampleFromGame, withTableStatus } from '../discord-sample';
import { parseDiscordStatus } from '../discord-status';
import type {
  DiscordOverrides, DiscordSample, DiscordSettings, DiscordStatus, PresenceTextDto,
} from '../discord-types';
import type { EngineError } from '../types';
import { extensions } from './extensions.svelte';
import { library } from './library.svelte';

export const DISCORD_ID = 'lapis-discord';
const SAVE_DELAY_MS = 300;
const PRESENCE_LANGUAGE = 'en';

/** The Discord presence settings: the defaults (the extension's own config) and a game's
 *  overrides (per-game extension settings), plus the game the preview is shown for. */
class DiscordStore {
  defaults = $state<DiscordSettings>(defaultDiscord());
  loaded = $state(false);
  error = $state<EngineError | null>(null);
  /** The extension's standing problem, such as a missing application id. */
  problem = $state<Pick<EngineError, 'code' | 'message'> | null>(null);
  /** The extension's live status; `null` until Settings > Discord has asked. */
  status = $state<DiscordStatus | null>(null);
  #sampleId = $state<string | null>(null);
  sample = $state<DiscordSample>(EXAMPLE_SAMPLE);
  /** The preview game's `#token` texts; `null` when no provider has any (or until read). */
  presence = $state<PresenceTextDto | null>(null);

  /** The feature shows only while `lapis-discord` is installed, enabled and without a problem.
   *  Not the registry: a service that provides no capability key (this one) is never listed there. */
  available = $derived(
    extensions.overview.extensions.some(
      (entry) => entry.id === DISCORD_ID && entry.enabled && entry.problem === null,
    ),
  );
  sampleId = $derived(this.#sampleId ?? library.games[0]?.id ?? null);
  /** Tags and collections of the library, for the rule editor's suggestions. */
  tags = $state<string[]>([]);
  collections = $state<string[]>([]);

  async load(): Promise<void> {
    try {
      const config = await api.extensionConfig(DISCORD_ID);
      this.defaults = parseDiscordSettings(config.value);
      this.problem = config.problem ?? null;
      this.#stored = this.defaults;
      this.error = null;
    } catch (caught) {
      this.error = toEngineError(caught);
    }
    try {
      const games = await api.listGames();
      this.tags = [...new Set(games.flatMap((game) => (game.effective ?? effectiveOf(game)).tags))].sort();
    } catch {
      // No suggestions without the list.
    }
    this.loaded = true;
    if (this.sampleId) await this.pick(this.sampleId);
  }

  /** The defaults show at once and are saved a moment after the last change; on failure the
   *  screen goes back to what is stored. */
  saveDefaults(next: DiscordSettings): void {
    this.defaults = next;
    this.#later('defaults', async () => {
      try {
        const saved = await api.setExtensionConfig(DISCORD_ID, defaultsPayload($state.snapshot(this.defaults) as DiscordSettings));
        this.#stored = parseDiscordSettings(saved.value);
        this.error = null;
      } catch (caught) {
        this.defaults = this.#stored;
        this.error = toEngineError(caught);
      }
    });
  }

  /** Asks the extension, when Settings > Discord opens. */
  async loadStatus(): Promise<void> {
    try {
      this.status = await api.discordStatus();
    } catch {
      // The chip stays as it was; the settings below still work.
    }
  }

  /** `extensionNotification` `statusChanged` of `lapis-discord`, in the shape of `status`. */
  statusChanged(extensionId: string, params: unknown): void {
    const next = extensionId.toLowerCase() === DISCORD_ID ? parseDiscordStatus(params) : null;
    if (next) this.status = next;
  }

  /** The extension's process started or stopped: asked again if the chip is showing. */
  processChanged(extensionId: string): void {
    if (extensionId.toLowerCase() === DISCORD_ID && this.status !== null) void this.loadStatus();
  }

  async overrides(gameId: string): Promise<DiscordOverrides> {
    return parseDiscordOverrides(await api.gameExtensionSettings(gameId, DISCORD_ID));
  }

  /** What Edit Game starts its Discord tab from; `overrides` stays null when the feature is
   *  unavailable or the read failed (then `error` says why and nothing is saved). */
  async forEdit(gameId: string): Promise<{ overrides: DiscordOverrides | null; error: EngineError | null }> {
    if (!this.available) return { overrides: null, error: null };
    try {
      return { overrides: await this.overrides(gameId), error: null };
    } catch (caught) {
      return { overrides: null, error: toEngineError(caught) };
    }
  }

  #stored = defaultDiscord();
  #timers = new Map<string, ReturnType<typeof setTimeout>>();

  #later(key: string, run: () => Promise<void>): void {
    clearTimeout(this.#timers.get(key));
    this.#timers.set(key, setTimeout(() => {
      this.#timers.delete(key);
      void run();
    }, SAVE_DELAY_MS));
  }

  /** `gameExtensionSettingsChanged`: the preview is read again when it shows that game. */
  settingsChanged(gameId: string, extensionId: string): void {
    if (extensionId.toLowerCase() === DISCORD_ID && gameId === this.sampleId) void this.pick(gameId);
  }

  /** `extensionConfigChanged`: the defaults are read again, if they were read before. */
  configChanged(extensionId: string): void {
    if (extensionId.toLowerCase() === DISCORD_ID && this.loaded && !this.#timers.has('defaults')) {
      void this.load();
    }
  }

  /** Shows the preview for another game. */
  async pick(gameId: string): Promise<void> {
    this.#sampleId = gameId;
    try {
      const game = await api.getGame(gameId);
      if (game && this.#sampleId === gameId) {
        this.sample = sampleFromGame(game);
        this.presence = null;
        void this.#loadPresence(gameId);
      }
    } catch {
      // The preview keeps the last game it had.
    }
  }

  /** The game's token texts, in English (the launcher has no other UI language yet). A failed
   *  read leaves the preview on the unresolved setting. */
  async #loadPresence(gameId: string): Promise<void> {
    try {
      const table = await api.presenceText(gameId, PRESENCE_LANGUAGE);
      if (this.#sampleId !== gameId) return;
      this.presence = table;
      this.sample = withTableStatus(this.sample, table);
    } catch {
      if (this.#sampleId === gameId) this.presence = null;
    }
  }
}

export const discord = new DiscordStore();
