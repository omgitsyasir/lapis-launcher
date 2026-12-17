import { SvelteMap } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import { cleanText, groupRows, rowsFrom } from '../friend-rows';
import { friendsAvailability, type FriendsAvailability } from '../friends-availability';
import type { FriendDocuments, FriendDto, StoreIdCollision } from '../friends-types';
import type { EngineError, EngineEvent } from '../types';
import { friendAvatars } from './friend-avatars.svelte';
import { toasts } from './toasts.svelte';
import { ui } from './ui.svelte';
import { userIdentity } from './user-identity.svelte';

type FriendEvent = Extract<
  EngineEvent,
  { type: 'friendChanged' | 'friendRequestReceived' | 'friendDocumentsChanged' | 'friendPresenceChanged' | 'storeIdCollision' | 'identityRotationSeen' | 'friendRotated' }
>;

const MOST_AT_ONCE = 8;

/** Friends as the engine reports them, plus their documents. The Friends page (01b) reads this. */
class FriendsStore {
  list = $state<FriendDto[]>([]);
  docs = new SvelteMap<string, FriendDocuments>();
  collisions = $state<StoreIdCollision[]>([]);
  loaded = $state(false);
  error = $state<EngineError | null>(null);
  /** `later` while core has no friends calls: the page says so and nothing else is read. */
  availability = $state<FriendsAvailability>('ready');
  now = $state(Date.now());
  #starting = false;

  rows = $derived(rowsFrom(this.list, this.docs, this.now));
  groups = $derived(groupRows(this.rows));
  incomingCount = $derived(this.groups.incoming.length);
  /** Steam account ids on friends' profiles: a new random id avoids these. */
  steamAccountIds = $derived(
    new Set(
      [...this.docs.values()]
        .flatMap((doc) => doc.profile?.storeIds ?? [])
        .filter((entry) => entry.namespace === 'steam')
        .map((entry) => entry.id),
    ),
  );

  /** Reads the list, the documents and the collisions; nothing happens until the identity is ready. Safe to call again. */
  async start(): Promise<void> {
    if (this.#starting || userIdentity.state?.state !== 'ready') return;
    this.#starting = true;
    try {
      await this.refreshList();
      if (this.availability === 'later') return;
      await this.#readAll();
      await this.refreshCollisions();
    } finally {
      this.#starting = false;
    }
  }

  async refreshList(): Promise<void> {
    try {
      this.list = await api.friends();
      this.error = null;
      this.availability = 'ready';
      this.now = Date.now();
      const ids = new Set(this.list.map((item) => item.userId));
      for (const userId of [...this.docs.keys()]) if (!ids.has(userId)) this.docs.delete(userId);
      this.#avatars();
    } catch (caught) {
      const failed = toEngineError(caught);
      this.availability = friendsAvailability(failed);
      this.error = this.availability === 'later' ? null : failed;
      if (this.availability === 'later') {
        this.list = [];
        this.docs.clear();
        this.collisions = [];
      }
    } finally {
      this.loaded = true;
    }
  }

  async readDocuments(userId: string): Promise<void> {
    if (this.list.find((item) => item.userId === userId)?.state === 'blocked') {
      this.docs.delete(userId);
      return;
    }
    try {
      this.docs.set(userId, await api.friendDocuments(userId));
      this.now = Date.now();
      this.#avatars();
    } catch {
      // The row keeps what the list says.
    }
  }

  async refreshCollisions(): Promise<void> {
    try {
      this.collisions = await api.storeIdCollisions();
    } catch {
      this.collisions = [];
    }
  }

  /** One of the engine's friend events. */
  async apply(event: FriendEvent): Promise<void> {
    if (this.availability === 'later') return;
    switch (event.type) {
      case 'friendChanged': {
        const before = new Map(this.list.map((item) => [item.userId, item.state]));
        await this.refreshList();
        // A new person, or a request that became a friendship: what they share changes with it.
        if (event.state !== 'none' && before.get(event.userId) !== event.state) await this.readDocuments(event.userId);
        break;
      }
      case 'friendRequestReceived': {
        const already = this.list.some((item) => item.userId === event.userId && item.state === 'incoming');
        await this.refreshList();
        await this.readDocuments(event.userId);
        if (already) break;
        const name = cleanText(event.displayName ?? '') || this.rows.find((row) => row.userId === event.userId)?.name || 'Someone';
        toasts.push(`${name} wants to be friends`, 'info', {
          label: 'Review',
          run: () => {
            ui.friendsTab = 'friends';
            ui.go({ kind: 'friends' });
          },
        });
        break;
      }
      case 'friendDocumentsChanged':
        await this.readDocuments(event.userId);
        break;
      case 'friendPresenceChanged':
        this.list = this.list.map((item) =>
          item.userId === event.userId
            ? { ...item, online: event.online, inGame: event.inGame, ...(event.online ? {} : { lastSeenMs: Date.now() }) }
            : item,
        );
        this.now = Date.now();
        break;
      case 'storeIdCollision':
        this.collisions = [
          ...this.collisions.filter((item) => !(item.namespace === event.namespace && item.friendUserId === event.friendUserId)),
          { namespace: event.namespace, friendUserId: event.friendUserId, shouldChange: event.shouldChange },
        ];
        break;
      case 'identityRotationSeen':
        await this.refreshList();
        break;
      case 'friendRotated':
        this.docs.delete(event.oldUserId);
        await this.refreshList();
        await this.readDocuments(event.newUserId);
        await this.refreshCollisions();
        break;
    }
  }

  async #readAll(): Promise<void> {
    const queue = this.list.filter((item) => item.state !== 'blocked').map((item) => item.userId);
    const worker = async (): Promise<void> => {
      for (let next = queue.shift(); next !== undefined; next = queue.shift()) await this.readDocuments(next);
    };
    await Promise.all(Array.from({ length: Math.min(MOST_AT_ONCE, queue.length) }, worker));
  }

  #avatars(): void {
    const hashes = new Set(
      this.rows.map((row) => row.avatarHash).filter((hash): hash is string => hash !== null),
    );
    friendAvatars.retain(hashes);
    hashes.forEach((hash) => void friendAvatars.ensure(hash));
  }
}

export const friends = new FriendsStore();
