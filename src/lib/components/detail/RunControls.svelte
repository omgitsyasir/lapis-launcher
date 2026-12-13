<script lang="ts">
  import Pause from 'lucide-svelte/icons/pause';
  import Play from 'lucide-svelte/icons/play';
  import ShieldOff from 'lucide-svelte/icons/shield-off';
  import Trash2 from 'lucide-svelte/icons/trash-2';
  import type { GameView } from '../../game';
  import { emulator } from '../../stores/emulator.svelte';
  import { library } from '../../stores/library.svelte';
  import Button from '../ui/Button.svelte';
  import UninstallDialog from './UninstallDialog.svelte';

  let { game }: { game: GameView } = $props();

  let dialog = $state<UninstallDialog>();
  let pending = $derived(library.pending.get(game.id));
  let running = $derived(game.state === 'Running');
  let suspended = $derived(game.state === 'Suspended');
  let refusal = $derived(emulator.info.get(game.id)?.suspendRefusal ?? null);
  // The engine refused to launch a protected title with its emulator still bound.
  let protectedLaunch = $derived(
    library.feedback.get(game.id)?.error?.code === 'overlay.protectedTitle',
  );

  $effect(() => {
    if (running || suspended) void emulator.loadInfo(game.id);
  });
</script>

{#if running || suspended}
  <Button
    icon={suspended ? Play : Pause}
    disabled={pending !== undefined || (running && refusal !== null)}
    title={running && refusal ? `Cannot suspend: ${refusal}` : undefined}
    onclick={() => void (suspended ? library.resume(game.id) : library.suspend(game.id))}
  >
    {suspended ? 'Resume' : 'Suspend'}
  </Button>
  {#if running && refusal}
    <span class="muted hint">Cannot suspend: {refusal}</span>
  {/if}
{/if}
{#if protectedLaunch}
  <Button
    icon={ShieldOff}
    disabled={emulator.pending.has(game.id)}
    onclick={() => void emulator.clear(game.id)}
  >
    Remove emulator
  </Button>
{/if}
{#if game.canUninstall}
  <Button
    variant="ghost"
    icon={Trash2}
    disabled={pending !== undefined || running || suspended}
    onclick={() => dialog?.show()}
  >
    Uninstall…
  </Button>
{/if}
<UninstallDialog bind:this={dialog} {game} />

<style>
  .hint {
    font-size: 0.8125rem;
  }
</style>
