import { api, toEngineError } from '../api';
import type { DeviceMember, P2pDevice, P2pEvent } from '../p2p-types';
import { isGroupRemote } from '../sync-group';
import { joinDevices, overallState } from '../sync-logic';
import type {
  Dataset, DeviceDto, OAuthProviders, RemoteDto, RemoteSchema, SyncStatus,
} from '../sync-types';
import type { EngineError, EngineEvent } from '../types';
import { extensions } from './extensions.svelte';
import { lockRemote, signInRemote, testRemote, unlockRemote } from './sync-remote-actions';
import { toasts } from './toasts.svelte';
import { ui } from './ui.svelte';

/** What a call hands back to the dialog that made it: nothing on success, else the error. */
type Failed = EngineError | null;

/** Devices & sync: this device, the other devices, and the remotes. Reads on open, then follows
 *  the engine's events. Errors stay with the place that caused them (`errors[key]`). */
class SyncStore {
  status = $state<SyncStatus | null>(null);
  remotes = $state<RemoteDto[]>([]);
  devices = $state<DeviceDto[]>([]);
  paired = $state<P2pDevice[]>([]);
  members = $state<DeviceMember[]>([]);
  oauth = $state<OAuthProviders | null>(null);
  schemas = $state<Record<string, RemoteSchema>>({});
  loaded = $state(false);
  /** A pass this window asked for is running. */
  running = $state(false);
  /** Remote ids a pass is running for, from the engine's events. */
  syncing = $state<Record<string, true>>({});
  /** Remote ids waiting for the browser sign-in. */
  signingIn = $state<Record<string, true>>({});
  /** Errors by place: `sync`, `device`, `devices`, `group`, `remotes`, `remote:<id>`, `link:<id>`. */
  errors = $state<Record<string, EngineError>>({});
  pending = $state<Record<string, true>>({});
  /** Something elsewhere asked for Settings › Devices & sync. */
  settingsWanted = $state(false);
  #started = false;

  /** The clouds and folders; the device group has its own place under My devices. */
  cloudRemotes = $derived(this.remotes.filter((item) => !isGroupRemote(item)));
  groupRemote = $derived(this.remotes.find(isGroupRemote) ?? null);
  thisDevice = $derived(this.devices.find((item) => item.isThisDevice) ?? null);
  rows = $derived(joinDevices(this.devices, this.paired, this.members));
  /** A pass is running: this window's, or one the engine reported. */
  busy = $derived(this.running || Object.keys(this.syncing).length > 0);
  overall = $derived(overallState(this.remotes, this.status, this.busy));
  /** A remote carries the saves dataset; true until the first read, so no chip says "off" early. */
  carriesSaves = $derived(!this.loaded || this.remotes.some((item) => item.datasets.includes('saves')));
  /** Devices other than this one, for the rail footer. */
  otherDevices = $derived(this.devices.filter((item) => !item.isThisDevice).length);
  /** The latest pass any remote finished, even while another needs attention. */
  lastSyncAt = $derived(
    this.remotes.map((item) => item.lastSyncAt ?? '').sort().at(-1) || this.status?.lastSyncAt || null,
  );
  /** An enabled `Remote` extension that works: remotes can be added through it. */
  remoteExtensions = $derived(
    extensions.overview.extensions.filter(
      (item) => item.kind === 'Remote' && item.enabled && item.problem === null,
    ),
  );

  isPending = (key: string): boolean => this.pending[key] === true;

  /** Runs one action by key, once at a time; the error is kept at `errorKey` and returned. */
  async act(key: string, errorKey: string, work: () => Promise<unknown>): Promise<Failed> {
    if (this.pending[key]) return null;
    this.pending[key] = true;
    delete this.errors[errorKey];
    try {
      await work();
      return null;
    } catch (caught) {
      const error = toEngineError(caught);
      this.errors[errorKey] = error;
      return error;
    } finally {
      delete this.pending[key];
    }
  }

  /** Subscribes once, then reads everything. Safe to call every time the page opens. */
  async start(): Promise<void> {
    if (!this.#started) {
      this.#started = true;
      try {
        await api.subscribe((event) => this.#apply(event));
        await api.subscribeP2p((event) => this.#applyP2p(event));
      } catch {
        // No engine to ask: the page shows what it can read.
      }
    }
    await Promise.all([extensions.reread(), this.#readAll()]);
    this.loaded = true;
  }

  async #readAll(): Promise<void> {
    await Promise.all([this.readRemotes(), this.readDevices(), this.readOauth()]);
  }

  async readRemotes(): Promise<void> {
    try {
      const [status, remotes] = await Promise.all([api.syncStatus(), api.remotes()]);
      this.status = status;
      this.remotes = remotes;
      for (const id of Object.keys(this.signingIn)) {
        const found = remotes.find((item) => item.remoteId === id);
        if (!found || found.status.state !== 'authRequired') delete this.signingIn[id];
      }
      delete this.errors.remotes;
    } catch (caught) {
      this.errors.remotes = toEngineError(caught);
    }
  }

  async readDevices(): Promise<void> {
    try {
      this.devices = await api.devices();
      delete this.errors.devices;
    } catch (caught) {
      this.errors.devices = toEngineError(caught);
    }
    await this.readPaired();
  }

  /** The pairing service may not be running; then there is simply nobody paired to list. */
  async readPaired(): Promise<void> {
    try {
      const [paired, members] = await Promise.all([api.p2pDevices(), api.p2pDeviceMembers()]);
      this.paired = paired;
      this.members = members;
    } catch {
      this.paired = [];
      this.members = [];
    }
  }

  async readOauth(): Promise<void> {
    try {
      this.oauth = await api.oauthProviders();
    } catch {
      this.oauth = null;
    }
  }

  /** The instance schema of a remote extension, read once. */
  async schemaOf(extensionId: string): Promise<RemoteSchema | null> {
    const known = this.schemas[extensionId];
    if (known) return known;
    try {
      const schema = await api.remoteSchema(extensionId);
      this.schemas[extensionId] = schema;
      return schema;
    } catch (caught) {
      this.errors[`schema:${extensionId}`] = toEngineError(caught);
      return null;
    }
  }

  #apply(event: EngineEvent): void {
    switch (event.type) {
      case 'remotesChanged':
      case 'extensionProcessChanged':
        void this.readRemotes();
        break;
      case 'devicesChanged':
        void this.readDevices();
        void this.readRemotes();
        break;
      case 'syncStateChanged':
        if (event.state === 'syncing') {
          this.syncing[event.remoteId ?? ''] = true;
        } else {
          delete this.syncing[event.remoteId ?? ''];
          void this.readRemotes();
        }
        break;
      case 'resync':
        void this.#readAll();
    }
  }

  #applyP2p(event: P2pEvent): void {
    if (event.type === 'friendsChanged' || event.type === 'statusChanged' || event.type === 'pairing') {
      void this.readPaired();
      void this.readDevices();
    }
  }

  // This device

  setDeviceName = (name: string) =>
    this.act('device-name', 'device', async () => {
      await api.setDeviceName(name.trim());
      await this.readDevices();
    });

  async syncNow(): Promise<void> {
    this.running = true;
    const error = await this.act('sync', 'sync', async () => {
      await api.syncNow();
    });
    this.running = false;
    if (error) toasts.push(`Sync did not finish: ${error.message}`, 'warn');
    await this.readRemotes();
    await this.readDevices();
  }

  // Other devices

  #link(row: { key: string }, work: () => Promise<unknown>) {
    return this.act(`link:${row.key}`, `link:${row.key}`, async () => {
      await work();
      await this.readDevices();
    });
  }

  unlink = (row: { p2pDeviceId: string | null; key: string }) =>
    this.#link(row, async () => row.p2pDeviceId && api.p2pDeviceUnlink(row.p2pDeviceId));

  finishLinking = (row: { p2pDeviceId: string | null; key: string }) =>
    this.#link(row, async () => row.p2pDeviceId && api.p2pDeviceFinishLinking(row.p2pDeviceId));

  /** Stops the pairing and forgets the device; a device only the engine knows is just forgotten. */
  removeDevice = (row: { p2pDeviceId: string | null; engineDeviceId: string | null; key: string }) =>
    this.#link(row, async () => {
      if (row.p2pDeviceId) await api.p2pDeviceRemove(row.p2pDeviceId, row.engineDeviceId ?? undefined);
      else if (row.engineDeviceId) await api.forgetDevice(row.engineDeviceId);
    });

  /** Points the sync extension at the daemon again ("Repair" on the device group). */
  repairGroup = () =>
    this.act('repair', 'group', async () => {
      await api.p2pDeviceSyncRepair();
      await this.readRemotes();
    });

  // Remotes

  /** One change to a remote; its error is kept at `remote:<id>` unless the caller shows it. */
  #remote(kind: string, remoteId: string, work: () => Promise<unknown>, errorKey = `remote:${remoteId}`) {
    return this.act(`${kind}:${remoteId}`, errorKey, async () => {
      await work();
      await this.readRemotes();
    });
  }

  /** The added remote, or the engine's error for the form to place. */
  async addRemote(
    extensionId: string,
    config: Record<string, unknown>,
    name: string,
  ): Promise<{ remote: RemoteDto | null; error: Failed }> {
    let remote: RemoteDto | null = null;
    const error = await this.act('add', 'add', async () => {
      remote = await api.addRemote(extensionId, config, name.trim() || undefined);
      await this.readRemotes();
    });
    return { remote, error };
  }

  updateRemote = (remoteId: string, config: Record<string, unknown>) =>
    this.#remote('edit', remoteId, () => api.updateRemote(remoteId, config), `edit:${remoteId}`);

  renameRemote = (remoteId: string, name: string) =>
    this.#remote('rename', remoteId, () => api.renameRemote(remoteId, name.trim()));

  setDatasets = (remoteId: string, datasets: Dataset[]) =>
    this.#remote('datasets', remoteId, () => api.setRemoteDatasets(remoteId, datasets));

  removeRemote = (remoteId: string) => this.#remote('remove', remoteId, () => api.removeRemote(remoteId));

  unlock = (remote: RemoteDto, passphrase: string) => unlockRemote(this, remote, passphrase);
  lock = (remote: RemoteDto) => lockRemote(this, remote);
  test = (remote: RemoteDto) => testRemote(this, remote);
  signIn = (remote: RemoteDto) => signInRemote(this, remote);

  cancelSignIn(remoteId: string): void {
    delete this.signingIn[remoteId];
  }

  /** Opens Settings at Devices & sync. */
  openSettings(): void {
    this.settingsWanted = true;
    ui.settingsOpen = true;
  }

  /** Leaves Settings for the Extensions page. */
  openExtensions(): void {
    ui.settingsOpen = false;
    ui.go({ kind: 'extensions' });
  }
}

export const sync = new SyncStore();
