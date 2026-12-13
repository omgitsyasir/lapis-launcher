<script lang="ts">
  import { shortId } from '../../format';
  import type { GameView } from '../../game';
  import { noticeText } from '../../status';
  import { sessions } from '../../stores/sessions.svelte';
  import Button from '../ui/Button.svelte';

  let { game }: { game: GameView } = $props();

  let session = $derived(sessions.last.get(game.id));
  let running = $derived(game.state === 'Running' || game.state === 'Suspended');

  function played(seconds: number): string {
    if (seconds < 60) return `${seconds} s`;
    return `${Math.floor(seconds / 60)} min ${seconds % 60} s`;
  }
</script>

{#if session && !running}
  {@const { summary } = session}
  <section aria-label="Last session" class="summary">
    <p>
      <strong>Last session</strong>
      <span class="mono">{played(summary.playedSeconds)}</span>
      {#if summary.exitCode !== null}
        · exit code <span class="mono">{summary.exitCode}</span>
      {/if}
      · snapshot <span class="mono">{summary.saveId ? shortId(summary.saveId) : 'none'}</span>
      {#if session.layers.length}
        · emulator removed after the run
      {/if}
    </p>
    {#each summary.notices as notice}
      <p class="muted" role="status">{noticeText(notice)}</p>
    {/each}
    {#each summary.errors as error}
      <p class="error" role="alert">{error}</p>
    {/each}
    <Button size="sm" variant="ghost" onclick={() => sessions.dismiss(game.id)}>Dismiss</Button>
  </section>
{/if}

<style>
  .summary {
    display: grid;
    gap: 0.25rem;
    justify-items: start;
    margin-bottom: 0.75rem;
    padding: 0.625rem 0.875rem;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    font-size: 0.8125rem;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
