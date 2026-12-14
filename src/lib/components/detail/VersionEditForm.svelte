<script lang="ts">
  import { untrack } from 'svelte';
  import { draftOf, toVersionInput } from '../../version-logic';
  import type { GameVersion, InstalledVersionInput } from '../../version-types';
  import { focusScope } from '../../focus-scope';
  import Button from '../ui/Button.svelte';

  type Props = {
    version: GameVersion | null;
    busy: boolean;
    onsave: (input: InstalledVersionInput) => void;
    oncancel: () => void;
  };

  let { version, busy, onsave, oncancel }: Props = $props();

  let draft = $state(untrack(() => draftOf(version)));
  let tried = $state(false);

  let result = $derived(toVersionInput($state.snapshot(draft)));
  let problem = $derived(!result.ok ? result.error : null);

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    tried = true;
    if (result.ok) onsave(result.input);
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    oncancel();
  }
</script>

<svelte:window {onkeydown} />

<form use:focusScope onsubmit={submit} aria-label="Edit installed version">
  <label>
    <span>Build id</span>
    <input class="mono" type="text" bind:value={draft.buildId} aria-describedby="version-problem" />
  </label>
  <label>
    <span>Branch</span>
    <input class="mono" type="text" bind:value={draft.branch} placeholder="Optional" />
  </label>
  <label>
    <span>Label</span>
    <input type="text" bind:value={draft.label} placeholder="Optional, such as 1.4.2" />
  </label>
  <label>
    <span>Depots</span>
    <textarea
      class="mono"
      rows="3"
      bind:value={draft.depotsText}
      placeholder="One per line: depotId [manifestId]"
    ></textarea>
  </label>
  <p class="problem" id="version-problem" role="alert">{tried || draft.buildId ? (problem ?? '') : ''}</p>
  <div class="buttons">
    <Button type="submit" variant="primary" disabled={busy || problem !== null}>Save</Button>
    <Button variant="ghost" onclick={oncancel}>Cancel</Button>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: 0.625rem;
  }

  label {
    display: grid;
    gap: 0.25rem;
  }

  textarea {
    padding: 0.5rem;
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
    background: var(--bg-surface);
    color: inherit;
    resize: vertical;
  }

  .problem {
    color: var(--status-error);
    font-size: 0.8125rem;
    overflow-wrap: anywhere;
  }

  .problem:empty {
    display: none;
  }

  .buttons {
    display: flex;
    gap: 0.5rem;
  }
</style>
