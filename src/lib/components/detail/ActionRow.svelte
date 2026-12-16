<script lang="ts">
  import X from 'lucide-svelte/icons/x';
  import { untrack } from 'svelte';
  import { formatArgs, parseArgs } from '../../launch-args';
  import type { ActionKind, Arch, LaunchAction, Os } from '../../edit-types';
  import Button from '../ui/Button.svelte';

  type Props = {
    action: LaunchAction;
    index: number;
    onremove: () => void;
    onprimary: () => void;
  };

  let { action = $bindable(), index, onremove, onprimary }: Props = $props();

  // Kept apart from action.arguments so typing a trailing space or an open quote is not reset.
  let text = $state(formatArgs(action.arguments ?? []));

  // The arguments changed from outside (a discard, a row removed above): show them again.
  $effect(() => {
    const args = JSON.stringify(action.arguments ?? []);
    if (JSON.stringify(parseArgs(untrack(() => text))) !== args) text = formatArgs(action.arguments ?? []);
  });

  const OSES: Os[] = ['windows', 'linux', 'macos'];
  const ARCHES: Arch[] = ['x86', 'x64', 'arm64'];
  const KINDS: ActionKind[] = ['game', 'tool', 'config', 'server', 'editor', 'other'];

  function toggleOs(os: Os, on: boolean): void {
    const rest = (action.os ?? []).filter((item) => item !== os);
    action.os = on ? [...rest, os] : rest;
  }
</script>

<li class="row">
  <div class="grid">
    <input bind:value={action.name} type="text" placeholder="Name" aria-label="Action {index + 1} name" />
    <input
      bind:value={action.executable}
      type="text"
      placeholder="Executable"
      aria-label="Action {index + 1} executable"
    />
    <input
      value={text}
      oninput={(event) => {
        text = event.currentTarget.value;
        action.arguments = parseArgs(text);
      }}
      type="text"
      placeholder="Arguments"
      aria-label="Action {index + 1} arguments"
    />
    <input
      value={action.workingDir ?? ''}
      oninput={(event) => (action.workingDir = event.currentTarget.value || null)}
      type="text"
      placeholder="Working folder"
      aria-label="Action {index + 1} working folder"
    />
  </div>
  <div class="options">
    <label>
      <input type="radio" name="primary-action" checked={action.isPrimary} onchange={onprimary} />
      Primary
    </label>
    {#each OSES as os (os)}
      <label>
        <input
          type="checkbox"
          checked={(action.os ?? []).includes(os)}
          onchange={(event) => toggleOs(os, event.currentTarget.checked)}
        />
        {os}
      </label>
    {/each}
    <select
      aria-label="Action {index + 1} architecture"
      value={action.arch ?? ''}
      onchange={(event) => (action.arch = (event.currentTarget.value || null) as Arch | null)}
    >
      <option value="">any arch</option>
      {#each ARCHES as arch (arch)}<option value={arch}>{arch}</option>{/each}
    </select>
    <select aria-label="Action {index + 1} kind" bind:value={action.kind}>
      {#each KINDS as kind (kind)}<option value={kind}>{kind}</option>{/each}
    </select>
    <Button variant="ghost" size="sm" icon={X} aria-label="Remove action {index + 1}" onclick={onremove} />
  </div>
</li>

<style>
  .row {
    display: grid;
    gap: 0.5rem;
    padding: 0.625rem var(--row-pad, 0);
    border-top: 1px solid var(--border-subtle);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
    gap: 0.5rem;
  }

  .options {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 0.875rem;
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
  }

  input[type='radio'],
  input[type='checkbox'] {
    accent-color: var(--accent);
  }
</style>
