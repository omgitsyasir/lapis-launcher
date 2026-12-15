<script lang="ts">
  import { formatBytes } from '../../format';
  import { TRANSFER_STATUS, transferActions } from '../../status';
  import { transfers } from '../../stores/transfers.svelte';
  import type { TransferJob } from '../../types';
  import ReadError from '../shell/ReadError.svelte';
  import Button from '../ui/Button.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  /** The job, as it was, whose discard is waiting for a second click. */
  let confirming = $state<string | null>(null);

  // Any change to the job, such as a resume elsewhere, drops the pending confirm.
  const asShown = (job: TransferJob) => `${job.id}:${job.state}:${job.updatedAt}`;
</script>

<ReadError what="transfers" error={transfers.error} />
<ul>
  {#each transfers.jobs as job (job.id)}
    {@const status = TRANSFER_STATUS[job.state]}
    {@const actions = transferActions(job)}
    {@const busy = transfers.busy.has(job.id)}
    {@const percent = job.bytesTotal
      ? Math.min(100, Math.round((job.bytesDone / job.bytesTotal) * 100))
      : null}
    <Card as="li">
      <h3>{job.title}</h3>
      <Pill tone={status.tone}>{status.label}</Pill>
      {#if percent !== null}
        <progress max="100" value={percent} aria-label="{job.title} progress"></progress>
      {:else if job.state === 'Running'}
        <progress aria-label="{job.title} progress"></progress>
      {/if}
      <p class="muted">
        {job.sourceLabel ?? job.driverKey}{#if job.destination}
          · <span class="mono">{job.destination}</span>{/if}
      </p>
      <p class="mono muted">
        {#if percent !== null}{percent}% ·{/if}
        {formatBytes(job.bytesDone)}
        {#if job.bytesTotal !== null}/ {formatBytes(job.bytesTotal)}{/if}
        {#if job.state === 'Running' && job.bytesPerSecond !== null}
          · {formatBytes(job.bytesPerSecond)}/s
        {/if}
      </p>
      {#if job.error}
        <p>{job.error.message}</p>
        {#if job.error.action}
          <p class="muted">{job.error.action}</p>
        {/if}
      {/if}
      {#if confirming === asShown(job)}
        <p>
          {job.state === 'Completed'
            ? 'Remove this finished transfer from the list? The installed files are kept.'
            : 'Discard this transfer and its downloaded files?'}
        </p>
        <div class="buttons">
          <Button
            size="sm"
            variant="primary"
            disabled={busy}
            onclick={() => {
              confirming = null;
              void transfers.discard(job);
            }}
          >
            Confirm discard
          </Button>
          <Button size="sm" onclick={() => (confirming = null)}>Keep</Button>
        </div>
      {:else}
        <div class="buttons">
          {#if actions.pause}
            <Button size="sm" disabled={busy} onclick={() => void transfers.pause(job)}>Pause</Button>
          {/if}
          {#if actions.resume}
            <Button size="sm" disabled={busy} onclick={() => void transfers.resume(job)}>Resume</Button>
          {/if}
          {#if actions.cancel}
            <Button size="sm" disabled={busy} onclick={() => void transfers.cancel(job)}>Cancel</Button>
          {/if}
          {#if actions.discard}
            <Button size="sm" variant="ghost" disabled={busy} onclick={() => (confirming = asShown(job))}>
              Discard
            </Button>
          {/if}
        </div>
      {/if}
    </Card>
  {:else}
    {#if !transfers.error}
      <li class="muted">No transfers.</li>
    {/if}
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

  progress:indeterminate {
    background: linear-gradient(90deg, var(--bg-active) 30%, var(--accent) 50%, var(--bg-active) 70%);
    background-size: 200% 100%;
    animation: sweep 1.4s linear infinite;
  }

  progress:indeterminate::-webkit-progress-bar {
    background: transparent;
  }

  @keyframes sweep {
    from {
      background-position: 100% 0;
    }
    to {
      background-position: -100% 0;
    }
  }

  p {
    font-size: 0.75rem;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 0.375rem;
    margin-top: 0.5rem;
  }
</style>
