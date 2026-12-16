<script lang="ts">
  // Wording rule: sentence case, ends with a full stop ("No config paths.").
  type Props = {
    text: string;
    hint?: string;
    as?: 'p' | 'li';
    /** A loading line: announced politely. */
    status?: boolean;
  };

  let { text, hint, as = 'p', status = false }: Props = $props();
</script>

<svelte:element this={as} class="muted" role={status ? 'status' : undefined}>
  {text}
  {#if hint}<span class="hint">{hint}</span>{/if}
</svelte:element>

<style>
  .hint {
    display: block;
  }
</style>
