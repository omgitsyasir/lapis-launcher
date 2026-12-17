<script lang="ts">
  import RefreshCw from 'lucide-svelte/icons/refresh-cw';
  import { maskEntry } from '../../../connection-logic';
  import { BEST_GUESS, type ReachabilitySummary } from '../../../connection-summary';
  import type { ConnectionStatus } from '../../../connection-types';
  import SettingsSection from '../../patterns/SettingsSection.svelte';
  import Button from '../../ui/Button.svelte';
  import Pill from '../../ui/Pill.svelte';
  import type { PillTone } from '../../../status';

  type Props = {
    status: ConnectionStatus;
    summary: ReachabilitySummary;
    refreshing: boolean;
    onrefresh: () => void;
  };

  let { status, summary, refreshing, onrefresh }: Props = $props();

  const TONE: Record<ReachabilitySummary['level'], PillTone> = {
    off: 'neutral', good: 'running', limited: 'warn', none: 'error',
  };
  const LABEL: Record<ReachabilitySummary['level'], string> = {
    off: 'Off', good: 'Direct', limited: 'Limited', none: 'Unlikely',
  };
  const IPV6_LABEL = { off: 'Off', listening: 'Listening', unavailable: 'Not available' } as const;
  const METHOD: Record<string, string> = { upnp: 'UPnP', natpmp: 'NAT-PMP', stun: 'STUN' };

  const ipv6Line = $derived(
    status.ipv6.address ? `${IPV6_LABEL[status.ipv6.state]} (${status.ipv6.address})` : IPV6_LABEL[status.ipv6.state],
  );
</script>

<SettingsSection title="Reachability">
  <div class="body">
    <div class="verdict" role="status">
      <h4>{summary.headline}</h4>
      <Pill tone={TONE[summary.level]}>{LABEL[summary.level]}</Pill>
      <Pill>Best guess</Pill>
      <Button size="sm" icon={RefreshCw} disabled={refreshing} onclick={onrefresh}>Refresh</Button>
    </div>
    {#if summary.reasons.length > 0}
      <ul class="why">
        {#each summary.reasons as reason (reason)}<li>{reason}</li>{/each}
      </ul>
    {/if}
    {#if summary.tips.length > 0}
      <ul class="why tips" aria-label="Tips">
        {#each summary.tips as tip (tip)}<li>{tip}</li>{/each}
      </ul>
    {/if}
    <details>
      <summary>Details</summary>
      <dl>
        <dt>Listening on</dt>
        <dd>
          {#each status.listen as address (address)}<span class="mono">{address}</span>{:else}None{/each}
        </dd>
        <dt>Port mappings</dt>
        <dd>
          {#each status.natMappings as map (map.protocol + map.external)}
            <span class="mono">
              {METHOD[map.method] ?? map.method} {map.protocol.toUpperCase()} {map.internal} to {map.external}
            </span>
          {:else}None{/each}
        </dd>
        <dt>External addresses</dt>
        <dd>
          {#each status.externalAddresses as address (address)}<span class="mono">{address}</span>{:else}None{/each}
        </dd>
        <dt>Relay</dt>
        <dd>{#if status.relay}<span class="mono">{maskEntry(status.relay)}</span>{:else}None{/if}</dd>
        <dt>Discovery servers</dt>
        <dd>
          {#each status.globalDiscovery as server (server.url)}
            <span class="mono">{maskEntry(server.url)}{server.error ? ` (${maskEntry(server.error)})` : ''}</span>
          {:else}None{/each}
        </dd>
        <dt>IPv6</dt>
        <dd>{ipv6Line}</dd>
      </dl>
      <p class="hint">{BEST_GUESS}</p>
    </details>
  </div>
</SettingsSection>

<style>
  .body {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: 0.875rem var(--space-4);
  }

  .verdict {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  h4 {
    margin: 0;
    margin-right: auto;
    font-weight: 600;
  }

  .why {
    margin: 0;
    padding-left: var(--space-5);
    color: var(--text-secondary);
  }

  .tips {
    color: var(--text-muted);
  }

  summary {
    cursor: pointer;
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--space-1) var(--space-4);
    margin: var(--space-2) 0;
    font-size: var(--text-sm);
  }

  dt {
    color: var(--text-muted);
  }

  dd {
    display: flex;
    flex-direction: column;
    margin: 0;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
