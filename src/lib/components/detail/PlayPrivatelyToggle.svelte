<script lang="ts">
  import type { GameView } from '../../game';
  import { runPrivacy } from '../../stores/run-privacy.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Toggle from '../ui/Toggle.svelte';

  let { game }: { game: GameView } = $props();

  // The same wording as the in-game HUD's switch.
  const LABEL = 'Play privately (this session)';

  let live = $derived(game.state === 'Running' || game.state === 'Suspended');
  let on = $derived(runPrivacy.private.get(game.id) ?? false);
  let error = $derived(runPrivacy.errors.get(game.id));

  $effect(() => {
    if (live) void runPrivacy.read(game.id);
    else runPrivacy.forget(game.id);
  });
</script>

{#if live}
  <div class="row">
    <Toggle
      checked={on}
      label={LABEL}
      disabled={runPrivacy.pending.has(game.id)}
      onchange={(next) => void runPrivacy.set(game.id, next)}
    />
    <div class="text">
      <span class="label">{LABEL}</span>
      <span class="hint">Hides what you're playing from presence services like Discord.</span>
    </div>
  </div>
  {#if error}
    <Notice tone="error" {error}>Play privately was not changed.</Notice>
  {/if}
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-bottom: var(--space-2);
  }

  .text {
    display: flex;
    flex-direction: column;
  }

  .label {
    font-weight: 600;
  }

  .hint {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }
</style>
