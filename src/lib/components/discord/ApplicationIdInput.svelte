<script lang="ts">
  import { applicationIdProblem } from '../../discord-complete';

  let { value, onchange }: { value: string; onchange: (id: string) => void } = $props();

  // A half-typed id stays on screen with a hint; only an empty or complete one is saved.
  let typed = $state<string | null>(null);
  const problem = $derived(typed === null ? null : applicationIdProblem(typed));

  function input(text: string): void {
    typed = text;
    if (applicationIdProblem(text) === null) onchange(text);
  }
</script>

<input
  type="text"
  inputmode="numeric"
  aria-label="Discord application id"
  placeholder="Lapis's own"
  maxlength="20"
  value={typed ?? value}
  oninput={(event) => input(event.currentTarget.value.replace(/\D/g, ''))}
  onblur={() => { if (problem === null) typed = null; }}
/>
{#if problem}<p class="hint" role="status">{problem}</p>{/if}
