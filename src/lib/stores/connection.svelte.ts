// Settings > Connection: the saved settings, the daemon's status and the restart that applies
// STUN, IPv6 and server changes. Follows the P2P stream, so a restart or a stopped service shows.

import { api, toEngineError } from '../api';
import type { ConnectionSettings, ConnectionSettingsView, ConnectionStatus } from '../connection-types';
import { maskEntry } from '../connection-logic';
import { describeP2pError } from '../p2p-errors';
import { ui } from './ui.svelte';

export class ConnectionStore {
  view = $state<ConnectionSettingsView | null>(null);
  status = $state<ConnectionStatus | null>(null);
  loaded = $state(false);
  saving = $state(false);
  restarting = $state(false);
  refreshing = $state(false);
  /** The text of the last failure, with any token hidden. */
  error = $state<string | null>(null);
  /** The list editors' unsaved text, kept while Settings is closed (Escape never discards it). */
  draft = $state<{ stun: string[]; discovery: string[]; relays: string[] } | null>(null);
  /** Something elsewhere asked for Settings › Connection. */
  settingsWanted = $state(false);
  #started = false;

  openSettings(): void {
    this.settingsWanted = true;
    ui.settingsOpen = true;
  }

  /** Subscribes once, then reads the settings and the status. Safe to call again. */
  async start(): Promise<void> {
    if (!this.#started) {
      this.#started = true;
      try {
        await api.subscribeP2p((event) => {
          if (event.type === 'connectionChanged' || event.type === 'statusChanged') void this.refreshStatus();
        });
      } catch {
        // No service to listen to: the status stays as it is.
      }
    }
    await this.load();
  }

  async load(): Promise<void> {
    try {
      this.view = await api.p2pConnectionSettings();
      this.status = await api.p2pConnectionStatus();
    } catch (caught) {
      this.#fail(caught);
    }
    this.loaded = true;
  }

  async refreshStatus(): Promise<void> {
    try {
      this.status = await api.p2pConnectionStatus();
    } catch (caught) {
      this.#fail(caught);
    }
  }

  /** The Refresh button: a visible read of the status. */
  async refresh(): Promise<void> {
    this.refreshing = true;
    this.error = null;
    await this.refreshStatus();
    this.refreshing = false;
  }

  /** Saves the whole settings object. Resolves true when it was saved. */
  async save(next: ConnectionSettings): Promise<boolean> {
    if (this.saving) return false;
    this.saving = true;
    this.error = null;
    try {
      const result = await api.p2pConnectionSetSettings(next);
      if (this.view) this.view = { ...this.view, settings: result.settings };
      if (this.status) this.status = { ...this.status, restartNeeded: result.restartNeeded };
      return true;
    } catch (caught) {
      this.#fail(caught);
      return false;
    } finally {
      this.saving = false;
    }
  }

  async restart(): Promise<void> {
    if (this.restarting) return;
    this.restarting = true;
    this.error = null;
    try {
      await api.p2pConnectionRestart();
      await this.refreshStatus();
    } catch (caught) {
      this.#fail(caught);
    } finally {
      this.restarting = false;
    }
  }

  #fail(caught: unknown): void {
    this.error = maskEntry(describeP2pError(toEngineError(caught)));
  }
}

export const connection = new ConnectionStore();
