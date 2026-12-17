import { SvelteMap } from 'svelte/reactivity';
import { api } from '../api';
import { avatarMime, checkAvatar } from '../avatar-check';

/**
 * Avatars by hash, as object URLs. Received bytes are checked (format, size, dimensions) before
 * they are given to the webview; a failed check stores `null` so the placeholder shows.
 */
class FriendAvatarStore {
  #urls = new SvelteMap<string, string | null>();
  #asked = new Set<string>();
  #pinned = new Set<string>();

  /** The object URL, or null while it loads, when there is no hash, or when the check failed. */
  url(hash: string | null | undefined): string | null {
    return hash ? (this.#urls.get(hash) ?? null) : null;
  }

  /** Keeps a hash (the user's own) through `retain`. */
  pin(hash: string | null): void {
    this.#pinned = new Set(hash ? [hash] : []);
  }

  async ensure(hash: string): Promise<void> {
    if (this.#asked.has(hash)) return;
    this.#asked.add(hash);
    try {
      const bytes = await api.avatar(hash);
      const checked = checkAvatar(bytes);
      this.#urls.set(
        hash,
        checked.ok ? URL.createObjectURL(new Blob([bytes as BlobPart], { type: avatarMime(checked.format) })) : null,
      );
    } catch {
      this.#urls.set(hash, null);
    }
  }

  /** Revokes the object URLs nothing refers to any more. */
  retain(hashes: Set<string>): void {
    for (const [hash, url] of [...this.#urls]) {
      if (hashes.has(hash) || this.#pinned.has(hash)) continue;
      if (url) URL.revokeObjectURL(url);
      this.#urls.delete(hash);
      this.#asked.delete(hash);
    }
  }
}

export const friendAvatars = new FriendAvatarStore();
