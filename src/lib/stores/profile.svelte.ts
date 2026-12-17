import { api, toEngineError } from '../api';
import { encodeAvatarFile } from '../avatar-canvas';
import { avatarMime } from '../avatar-check';
import { createToastsSwitch } from '../friend-settings';
import type { DeviceVisibility, IdentitySettings, MyDocuments, ProfileInput, RelaySettings } from '../profile-types';
import type { EngineError } from '../types';
import { friendAvatars } from './friend-avatars.svelte';

/** The user's own profile, privacy settings and the in-game toast switch (Settings > Identity). */
class ProfileStore {
  docs = $state<MyDocuments | null>(null);
  settings = $state<IdentitySettings | null>(null);
  /** Null while core has no friend settings (or before the first read): the section is hidden. */
  toastsInGame = $state<boolean | null>(null);
  /** Why the switch could not be read; the section then shows this instead of hiding. */
  toastsError = $state<EngineError | null>(null);
  /** Read apart from the profile, so a core without friend settings does not fail the page. */
  #toasts = createToastsSwitch(api, this, toEngineError);
  loading = $state(false);
  loaded = $state(false);
  error = $state<EngineError | null>(null);
  /** One flag per action, so each control shows its own busy state. */
  busy = $state<Record<string, boolean>>({});
  /** The avatar just sent, shown at once from the bytes instead of waiting for the engine. */
  #local = $state<string | null>(null);

  avatarUrl = $derived(this.#local ?? friendAvatars.url(this.docs?.profile?.avatar?.hash));

  async load(): Promise<void> {
    this.loading = true;
    this.error = null;
    try {
      void this.#toasts.read();
      const [docs, settings] = await Promise.all([api.myDocuments(), api.identitySettings()]);
      this.docs = docs;
      this.settings = settings;
      this.loaded = true;
      const hash = docs.profile?.avatar?.hash ?? null;
      friendAvatars.pin(hash);
      if (hash) await friendAvatars.ensure(hash);
      this.#dropLocal();
    } catch (caught) {
      this.error = toEngineError(caught);
    } finally {
      this.loading = false;
    }
  }

  /** The identity changed: read again, but only if the page has been read before. */
  reloadIfLoaded(): void {
    if (this.loaded) void this.load();
  }

  saveProfile(input: ProfileInput): Promise<EngineError | null> {
    return this.#act('profile', async () => {
      await api.setProfile(input);
      this.docs = await api.myDocuments();
    });
  }

  chooseAvatar(file: File): Promise<EngineError | null> {
    return this.#act('avatar', async () => {
      const fitted = await encodeAvatarFile(file);
      this.#dropLocal();
      this.#local = URL.createObjectURL(new Blob([fitted.bytes as BlobPart], { type: avatarMime(fitted.format) }));
      try {
        await api.setAvatar(fitted.bytes);
      } catch (caught) {
        this.#dropLocal();
        throw caught;
      }
      await this.load();
    });
  }

  removeAvatar(): Promise<EngineError | null> {
    return this.#act('avatar', async () => {
      await api.clearAvatar();
      this.#dropLocal();
      await this.load();
    });
  }

  setVisibility(deviceVisibility: DeviceVisibility): Promise<EngineError | null> {
    return this.#act('visibility', async () => {
      this.settings = await api.setIdentitySettings({ deviceVisibility });
    });
  }

  setRelay(relay: Partial<RelaySettings>): Promise<EngineError | null> {
    return this.#act('relay', async () => {
      const merged = { ...this.settings?.relay, ...relay } as RelaySettings;
      this.settings = await api.setIdentitySettings({ relay: merged });
    });
  }

  setToastsInGame(on: boolean): Promise<EngineError | null> {
    return this.#act('toasts', () => this.#toasts.write(on));
  }

  #dropLocal(): void {
    if (this.#local) URL.revokeObjectURL(this.#local);
    this.#local = null;
  }

  async #act(key: string, work: () => Promise<void>): Promise<EngineError | null> {
    this.busy[key] = true;
    this.error = null;
    try {
      await work();
      return null;
    } catch (caught) {
      return toEngineError(caught);
    } finally {
      this.busy[key] = false;
    }
  }
}

export const profile = new ProfileStore();
