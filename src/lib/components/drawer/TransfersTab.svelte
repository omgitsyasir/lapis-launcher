<script lang="ts">
  import { formatBytes } from '../../format';
  import { TRANSFER_STATUS } from '../../status';
  import { library } from '../../stores/library.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
</script>

<ul>
  {#each library.transfers as item (item.id)}
    {@const status = TRANSFER_STATUS[item.state]}
    {@const percent = Math.round((item.bytesDone / item.bytesTotal) * 100)}
    <Card as="li">
      <h3>{item.title}</h3>
      <Pill tone={status.tone}>{status.label}</Pill>
      <progress max="100" value={percent} aria-label="{item.title} progress"></progress>
      <p class="mono muted">
        {percent}% · {formatBytes(item.bytesDone)} / {formatBytes(item.bytesTotal)}
        {#if item.state === 'active'}· {formatBytes(item.speedBps)}/s{/if}
      </p>
    </Card>
  {:else}
    <li class="muted">No transfers.</li>
  {/each}
</ul>

<style>
  ul {
    display: grid;
    gap: 0.5rem;
  }

  h3 {
    margin-bottom: 0.375rem;
  }

  progress {
    display: block;
    width: 100%;
    height: 0.375rem;
    margin: 0.5rem 0 0.25rem;
    appearance: none;
    border: 0;
    border-radius: 999px;
    background: var(--bg-active);
    overflow: hidden;
  }

  progress::-webkit-progress-bar {
    background: var(--bg-active);
  }

  progress::-webkit-progress-value {
    background: var(--accent);
  }

  progress::-moz-progress-bar {
    background: var(--accent);
  }

  p {
    font-size: 0.75rem;
  }
</style>
