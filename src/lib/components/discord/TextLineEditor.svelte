<script lang="ts">
  import { PRESET_CHOICES, TOKENS } from '../../discord-options';
  import type { TextLine } from '../../discord-types';
  import Button from '../ui/Button.svelte';
  import ChoiceSelect from './ChoiceSelect.svelte';

  type Props = { label: string; line: TextLine; onchange: (line: TextLine) => void };

  let { label, line, onchange }: Props = $props();
  let input = $state<HTMLInputElement>();

  // A token goes in at the cursor, or at the end.
  function insert(token: string): void {
    const at = input?.selectionStart ?? line.template.length;
    const end = input?.selectionEnd ?? at;
    onchange({ ...line, template: line.template.slice(0, at) + token + line.template.slice(end) });
    input?.focus();
  }
</script>

<div class="editor">
  <ChoiceSelect
    {label}
    value={line.preset}
    choices={PRESET_CHOICES}
    onchange={(preset) => onchange({ ...line, preset })}
  />
  {#if line.preset === 'custom'}
    <input
      bind:this={input}
      type="text"
      class="template"
      maxlength="128"
      placeholder="Template, like {'{title}'} - {'{platform}'}"
      aria-label="{label} template"
      value={line.template}
      oninput={(event) => onchange({ ...line, template: event.currentTarget.value })}
    />
    <div class="chips" role="group" aria-label="Insert a token">
      {#each TOKENS as token (token)}
        <Button size="sm" class="mono" onclick={() => insert(token)}>{token}</Button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .editor {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .template {
    flex: 1 1 12rem;
    min-width: 0;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    flex-basis: 100%;
  }
</style>
