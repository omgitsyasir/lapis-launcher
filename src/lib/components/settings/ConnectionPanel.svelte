<script lang="ts">
  import { onMount } from 'svelte';
  import Wifi from 'lucide-svelte/icons/wifi';
  import { listProblem, checkDiscovery, checkRelay, checkStun, normalizeList, sameList } from '../../connection-logic';
  import { summarizeReachability } from '../../connection-summary';
  import type { ConnectionSettings } from '../../connection-types';
  import { connection } from '../../stores/connection.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import Notice from '../patterns/Notice.svelte';
  import SaveBar from '../patterns/SaveBar.svelte';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import AdvancedServers from './connection/AdvancedServers.svelte';
  import HelpOthers from './connection/HelpOthers.svelte';
  import ReachabilityStatus from './connection/ReachabilityStatus.svelte';
  import StunServers from './connection/StunServers.svelte';

  const IPV6_REASON = {
    'no-address': 'This network gives this PC no public IPv6 address',
    'bind-failed': 'This PC could not listen on IPv6',
    'daemon-refused': 'The peer-to-peer service did not accept IPv6',
  } as const;

  let stun = $state<string[]>([]);
  let discovery = $state<string[]>([]);
  let relays = $state<string[]>([]);
  let ready = $state(false);
  let dock = $state<HTMLElement>();
  let panel = $state<HTMLElement>();

  let saved = $derived(connection.view?.settings ?? null);
  let status = $derived(connection.status);
  let dirty = $derived(
    saved !== null &&
      !(sameList(stun, saved.stunServers) && sameList(discovery, saved.discoveryServers) && sameList(relays, saved.relays)),
  );
  let blocked = $derived(
    listProblem(stun, checkStun) !== null ||
      listProblem(discovery, checkDiscovery) !== null ||
      listProblem(relays, checkRelay) !== null,
  );
  let summary = $derived(
    status ? summarizeReachability(status, status.helping, saved?.stunServers.length ?? 0) : null,
  );

  function fill(): void {
    if (!saved) return;
    stun = [...saved.stunServers];
    discovery = [...saved.discoveryServers];
    relays = [...saved.relays];
  }

  onMount(() => {
    void connection.start().then(() => {
      const kept = connection.draft;
      if (kept) {
        stun = [...kept.stun];
        discovery = [...kept.discovery];
        relays = [...kept.relays];
      } else fill();
      ready = true;
    });
  });

  $effect(() => {
    if (ready) connection.draft = { stun: [...stun], discovery: [...discovery], relays: [...relays] };
  });

  /** Toggles and the select save the saved lists, so a pending draft is never written by them. */
  const saveNow = (next: ConnectionSettings) => void connection.save(next);

  async function saveDraft(): Promise<void> {
    if (!saved) return;
    const ok = await connection.save({
      ...saved,
      stunServers: normalizeList(stun),
      discoveryServers: normalizeList(discovery),
      relays: normalizeList(relays),
    });
    if (ok) fill();
    if (!dirty) panel?.focus();
  }

  function discard(): void {
    fill();
    if (dock?.contains(document.activeElement)) panel?.focus();
  }
</script>

<div class="panel" tabindex="-1" aria-label="Connection" bind:this={panel}>
  {#if !connection.loaded}
    <EmptyState text="Reading the connection settings…" status />
  {:else if saved && connection.view}
    {#if status?.running && summary}
      <ReachabilityStatus
        {status}
        {summary}
        refreshing={connection.refreshing}
        onrefresh={() => void connection.refresh()}
      />
      {#if status.restartNeeded}
        <div class="restart">
          <Notice tone="warn" boxed>
            STUN, IPv6 and server changes apply when peer-to-peer restarts. Transfers in progress are paused.
          </Notice>
          <Button variant="primary" disabled={connection.restarting} onclick={() => void connection.restart()}>
            {connection.restarting ? 'Restarting…' : 'Restart now'}
          </Button>
        </div>
      {/if}
    {:else}
      <SettingsSection title="Reachability">
        <div class="empty">
          <EmptyState text="Peer-to-peer is not running." hint="The status will appear here when it runs. You can still change and save the settings below." />
        </div>
      </SettingsSection>
    {/if}

    <StunServers bind:items={stun} defaults={connection.view.defaults.stunServers} />

    <SettingsSection title="IPv6">
      <SettingsRow
        title="Use IPv6 when available"
        icon={Wifi}
        description={status?.running && status.ipv6.setting && status.ipv6.state === 'unavailable'
          ? `Friends can reach you over IPv6 when your network has it. ${IPV6_REASON[status.ipv6.reason ?? 'no-address']}.`
          : 'Friends can reach you over IPv6 when your network has it.'}
      >
        {#snippet control()}
          {#if status?.running && status.ipv6.setting && status.ipv6.state === 'unavailable'}
            <Pill>Not available on this network</Pill>
          {/if}
          <Toggle
            checked={saved.ipv6}
            label="Use IPv6 when available"
            disabled={connection.saving}
            onchange={(next) => saveNow({ ...saved, ipv6: next })}
          />
        {/snippet}
      </SettingsRow>
    </SettingsSection>

    <HelpOthers settings={saved} busy={connection.saving} onsave={saveNow} />
    <AdvancedServers bind:discovery bind:relays />
    {#if connection.error}<Notice tone="error">{connection.error}</Notice>{/if}
  {:else}
    <Notice tone="error">{connection.error ?? 'The connection settings could not be read.'}</Notice>
  {/if}

  <div class="dock" bind:this={dock}>
    <SaveBar
      {dirty}
      busy={connection.saving}
      saveDisabled={blocked}
      onsave={() => void saveDraft()}
      ondiscard={discard}
    />
  </div>
</div>

<style>
  .panel:focus {
    outline: none;
  }

  .restart {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin: calc(var(--space-2) * -1) 0 var(--space-5);
  }

  .empty {
    padding: 0.875rem var(--space-4);
  }

  /* Its height is the SaveBar's reserve: none while hidden, room for the bar while shown. */
  .dock {
    position: sticky;
    bottom: 0;
  }
</style>
