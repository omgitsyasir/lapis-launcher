import { api, toEngineError } from '../api';
import type { EngineError } from '../types';
import type { AppInfo, UpdateInfo } from '../update-types';
import { activity } from './activity.svelte';

type Phase = 'idle' | 'checking' | 'upToDate' | 'available' | 'confirming' | 'installing' | 'noRelease' | 'error';

/** Settings > About: the version and a manual, confirm-before-install update check. */
class UpdatesStore {
  info = $state<AppInfo | null>(null);
  phase = $state<Phase>('idle');
  update = $state<UpdateInfo | null>(null);
  error = $state<EngineError | null>(null);

  async load(): Promise<void> {
    if (this.info) return;
    try {
      this.info = await api.appInfo();
    } catch (caught) {
      this.#fail(caught);
    }
  }

  async check(): Promise<void> {
    if (this.phase === 'checking' || this.phase === 'installing') return;
    this.phase = 'checking';
    this.error = null;
    try {
      this.update = await api.checkUpdate();
      this.phase = this.update ? 'available' : 'upToDate';
    } catch (caught) {
      const error = toEngineError(caught);
      if (error.code === 'update.noRelease') {
        this.phase = 'noRelease';
        activity.add('info', 'update', error.message);
      } else {
        this.#fail(caught);
      }
    }
  }

  askInstall(): void {
    if (this.phase === 'available') this.phase = 'confirming';
  }

  cancel(): void {
    if (this.phase === 'confirming') this.phase = 'available';
  }

  async install(): Promise<void> {
    if (this.phase !== 'confirming' || !this.update) return;
    const version = this.update.version;
    this.phase = 'installing';
    activity.add('info', 'update', `Installing Lapis Launcher ${version}`);
    try {
      await api.installUpdate(version);
    } catch (caught) {
      this.#fail(caught);
    }
  }

  #fail(caught: unknown): void {
    this.error = toEngineError(caught);
    this.phase = 'error';
    activity.add('error', 'update', this.error.message);
  }
}

export const updates = new UpdatesStore();
