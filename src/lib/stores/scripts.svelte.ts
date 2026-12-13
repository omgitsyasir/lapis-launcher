import { api, toEngineError } from '../api';
import type { GameScripts, Hook, ScriptHook, ScriptReport, ScriptsSettings } from '../script-types';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { ui } from './ui.svelte';

/** Launch scripts: the opt-in switch and the three global hooks. */
class ScriptsStore {
  settings = $state<ScriptsSettings | null>(null);
  busy = $state(false);
  error = $state<EngineError | null>(null);
  /** Set when something asks for the Scripts section; Settings takes it and clears it. */
  wanted = $state(false);

  /** Opens Settings on the Scripts section. */
  show(): void {
    this.wanted = true;
    ui.settingsOpen = true;
  }

  async load(): Promise<void> {
    await this.#run(async () => (this.settings = await api.scriptsSettings()));
  }

  async setEnabled(on: boolean): Promise<boolean> {
    const global = $state.snapshot(this.settings?.global) ?? NONE();
    return this.#run(async () => {
      await api.setScriptsSettings({ enabled: on, global });
      this.settings = { enabled: on, global };
      activity.add('info', 'launch', `Game scripts turned ${on ? 'on' : 'off'}`);
    });
  }

  async saveGlobal(global: GameScripts): Promise<boolean> {
    const enabled = this.settings?.enabled ?? false;
    return this.#run(async () => {
      await api.setScriptsSettings({ enabled, global });
      this.settings = { enabled, global };
      activity.add('info', 'launch', 'Global scripts saved');
    });
  }

  /** Runs one hook now; the engine's error comes back as a value, never thrown. */
  async test(gameId: string | null, hook: Hook, script: ScriptHook): Promise<ScriptReport | EngineError> {
    try {
      return await api.testScript(gameId, hook, script);
    } catch (caught) {
      return toEngineError(caught);
    }
  }

  async #run(work: () => Promise<unknown>): Promise<boolean> {
    this.busy = true;
    this.error = null;
    try {
      await work();
      return true;
    } catch (caught) {
      this.error = toEngineError(caught);
      return false;
    } finally {
      this.busy = false;
    }
  }
}

const NONE = (): GameScripts => ({ preLaunch: null, postLaunch: null, postExit: null });

export const scripts = new ScriptsStore();
