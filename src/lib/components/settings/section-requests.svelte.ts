// Something elsewhere in the window can ask Settings to open at one of its sections (a "wanted"
// flag on a store). This follows those requests, once each, so the modal need not know them all.

import { connection } from '../../stores/connection.svelte';
import { identity } from '../../stores/identity.svelte';
import { p2p } from '../../stores/p2p.svelte';
import { processor } from '../../stores/processor.svelte';
import { scripts } from '../../stores/scripts.svelte';
import { sync } from '../../stores/sync.svelte';
import { ui } from '../../stores/ui.svelte';

const discordWanted = $state({ value: false });

/** Opens Settings at Discord. */
export function openDiscordSettings(): void {
  discordWanted.value = true;
  ui.settingsOpen = true;
}

const REQUESTS: { id: string; pending: () => boolean; clear: () => void }[] = [
  { id: 'discord', pending: () => discordWanted.value, clear: () => (discordWanted.value = false) },
  { id: 'identity', pending: () => identity.wanted, clear: () => (identity.wanted = false) },
  { id: 'processor', pending: () => processor.wanted, clear: () => (processor.wanted = false) },
  { id: 'scripts', pending: () => scripts.wanted, clear: () => (scripts.wanted = false) },
  { id: 'sync', pending: () => sync.settingsWanted, clear: () => (sync.settingsWanted = false) },
  { id: 'p2p', pending: () => p2p.settingsWanted, clear: () => (p2p.settingsWanted = false) },
  { id: 'connection', pending: () => connection.settingsWanted, clear: () => (connection.settingsWanted = false) },
];

/** Call while the modal is being set up; `go` moves to the section and clears the search. */
export function followSectionRequests(go: (id: string) => void): void {
  $effect(() => {
    for (const request of REQUESTS) {
      if (!request.pending()) continue;
      request.clear();
      go(request.id);
    }
  });
}
