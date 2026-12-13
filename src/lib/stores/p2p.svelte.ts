import { api, toEngineError } from '../api';
import { describeP2pError } from '../p2p-errors';
import type { Friend, P2pEvent, P2pStatus, PairingInfo, PairMode } from '../p2p-types';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { extensions } from './extensions.svelte';
import { library } from './library.svelte';
import { p2pOffers } from './p2p-offers.svelte';
import { ui } from './ui.svelte';

class P2pStore {
  status = $state<P2pStatus | null>(null);
  friends = $state<Friend[]>([]);
  pairing = $state<PairingInfo | null>(null);
  /** What the last pairing ended with: from the call, or from the other device. */
  pairNotice = $state<{ ok: boolean; message: string } | null>(null);
  error = $state<EngineError | null>(null);
  /** Work in flight by key, so a button cannot start the same thing twice. */
  pending = $state<Record<string, true>>({});
  loaded = $state(false);
  /** Something elsewhere asked for Settings > P2P. */
  settingsWanted = $state(false);
  #started = false;

  running = $derived(this.status?.state === 'running');

  openSettings(): void {
    this.settingsWanted = true;
    ui.settingsOpen = true;
  }

  isPending = (key: string): boolean => this.pending[key] === true;

  #fail(caught: unknown): EngineError {
    const error = toEngineError(caught);
    this.error = error;
    activity.add('error', 'p2p', describeP2pError(error));
    return error;
  }

  /** Runs one action by key; resolves `null` on success, else the error shown for it. */
  async act(key: string, work: () => Promise<unknown>): Promise<EngineError | null> {
    if (this.pending[key]) return null;
    this.pending[key] = true;
    this.error = null;
    try {
      await work();
      return null;
    } catch (caught) {
      return this.#fail(caught);
    } finally {
      delete this.pending[key];
    }
  }

  /** Subscribes once, then reads what is there. Safe to call from anywhere. */
  async start(): Promise<void> {
    if (this.#started) return;
    this.#started = true;
    try {
      await api.subscribeP2p((event) => void this.#apply(event));
      await this.refreshStatus();
    } catch {
      // No service to ask (the engine did not open): the status stays unknown.
    }
    this.loaded = true;
  }

  async refreshStatus(): Promise<void> {
    this.#take(await api.p2pStatus());
  }

  /** Takes a status and reads whatever only exists while the service runs. */
  #take(status: P2pStatus): void {
    const was = this.running;
    this.status = status;
    if (status.state === 'running') {
      void this.refreshFriends();
      void p2pOffers.readAll();
    } else if (was) {
      this.friends = [];
      this.pairing = null;
      p2pOffers.clear();
    }
  }

  async refreshFriends(): Promise<void> {
    try {
      this.friends = await api.p2pFriends();
    } catch (caught) {
      this.#fail(caught);
    }
  }

  async #apply(event: P2pEvent): Promise<void> {
    switch (event.type) {
      case 'statusChanged': {
        const changed = event.status.state !== this.status?.state;
        this.#take(event.status);
        if (changed) {
          activity.add(event.status.state === 'failed' ? 'error' : 'info', 'p2p', `Peer-to-peer is ${event.status.state}`);
        }
        // Games can be sent only while the service runs.
        void library.readAll().catch(() => undefined);
        break;
      }
      case 'friendsChanged':
        await this.refreshFriends();
        break;
      case 'pairing':
        this.pairNotice = { ok: event.ok, message: event.message };
        if (event.ok) this.pairing = null;
        activity.add(event.ok ? 'info' : 'warn', 'p2p', event.message);
        break;
      default:
        p2pOffers.apply(event);
    }
  }

  async setEnabled(enabled: boolean): Promise<void> {
    await this.act('enable', async () => {
      await api.p2pSetEnabled(enabled);
      await extensions.reread();
      await this.refreshStatus();
    });
  }

  async retry(): Promise<void> {
    await this.act('retry', async () => this.#take(await api.p2pRetry()));
  }

  setDeviceName = (name: string) =>
    this.act('name', async () => {
      await api.p2pSetDeviceName(name.trim());
      await this.refreshStatus();
    });

  forgetDevice = () =>
    this.act('forget', async () => {
      await api.p2pForgetDevice();
      this.friends = [];
      await this.refreshStatus();
    });

  async startPairing(mode: PairMode): Promise<void> {
    this.pairNotice = null;
    await this.act('pair-start', async () => {
      this.pairing = await api.p2pPairStart(mode);
    });
  }

  async cancelPairing(): Promise<void> {
    const session = this.pairing;
    this.pairing = null;
    if (session) await this.act('pair-cancel', () => api.p2pPairCancel(session.sessionId));
  }

  /** The error stays with the caller, who shows it inline. */
  async accept(codeOrUri: string, name: string): Promise<EngineError | null> {
    this.pairNotice = null;
    return this.act('pair-accept', async () => {
      const friend = await api.p2pPairAccept(codeOrUri.trim(), name.trim() || undefined);
      this.pairing = null;
      this.pairNotice = { ok: true, message: `Paired with ${friend.name}.` };
      await this.refreshFriends();
    });
  }

  renameFriend = (deviceId: string, name: string) =>
    this.act(`rename:${deviceId}`, async () => {
      await api.p2pRenameFriend(deviceId, name.trim());
      await this.refreshFriends();
    });

  removeFriend = (deviceId: string) =>
    this.act(`remove:${deviceId}`, async () => {
      await api.p2pRemoveFriend(deviceId);
      await Promise.all([this.refreshFriends(), p2pOffers.readAll()]);
    });
}

export const p2p = new P2pStore();
