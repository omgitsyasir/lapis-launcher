<script lang="ts">
  import { parseSteamKeys, STEAM_KEY_MAX } from '../../discord-complete';

  let { value, onchange }: { value: string[]; onchange: (keys: string[]) => void } = $props();

  // What is typed stays on screen; only the names that fit are saved.
  let typed = $state<string | null>(null);
  const tooLong = $derived(typed !== null && parseSteamKeys(typed).tooLong);

  function input(text: string): void {
    typed = text;
    onchange(parseSteamKeys(text).keys);
  }
</script>

<input
  type="text"
  aria-label="Chosen fields"
  placeholder="status, score"
  value={typed ?? value.join(', ')}
  oninput={(event) => input(event.currentTarget.value)}
  onblur={() => (typed = null)}
/>
{#if tooLong}<p class="hint" role="status">Each field name is at most {STEAM_KEY_MAX} characters; longer ones are not saved.</p>{/if}
