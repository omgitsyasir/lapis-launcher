<script lang="ts">
  import X from 'lucide-svelte/icons/x';
  import type { Os, SavePathRule } from '../../edit-types';
  import ProblemRow from '../patterns/ProblemRow.svelte';
  import Button from '../ui/Button.svelte';
  import Toggle from '../ui/Toggle.svelte';

  /** `core`: core's own refusal; otherwise the local hint shown while typing. */
  type RowProblem = { message: string; code: string; core: boolean };
  type Props = { rule: SavePathRule; index: number; problem?: RowProblem | null; onremove: () => void };

  let { rule = $bindable(), index, problem = null, onremove }: Props = $props();

  const OSES: Os[] = ['windows', 'linux', 'macos'];

  function toggleOs(os: Os, on: boolean): void {
    const rest = rule.os.filter((item) => item !== os);
    rule.os = on ? [...rest, os] : rest;
  }
</script>

<li class="row">
  <input
    bind:value={rule.path}
    type="text"
    placeholder={'{InstallDir}/saves or %APPDATA%/Game'}
    aria-label="Rule {index + 1} path"
  />
  <input
    value={rule.include.join(', ')}
    oninput={(event) =>
      (rule.include = event.currentTarget.value.split(',').map((item) => item.trim()).filter(Boolean))}
    type="text"
    placeholder="File patterns, e.g. *.sav, slot?.dat (empty: everything)"
    aria-label="Rule {index + 1} file patterns"
  />
  <div class="options">
    <span class="inline">
      Subfolders
      <Toggle
        label="Rule {index + 1} includes subfolders"
        checked={rule.recursive}
        onchange={(checked) => (rule.recursive = checked)}
      />
    </span>
    {#each OSES as os (os)}
      <label>
        <input
          type="checkbox"
          checked={rule.os.includes(os)}
          onchange={(event) => toggleOs(os, event.currentTarget.checked)}
        />
        {os}
      </label>
    {/each}
    <Button variant="ghost" size="sm" icon={X} aria-label="Remove rule {index + 1}" onclick={onremove} />
  </div>
  {#if problem}
    {#if problem.core}
      <ProblemRow message={problem.message} code={problem.code} />
    {:else}
      <p class="hint">{problem.message}</p>
    {/if}
  {/if}
</li>

<style>
  .row {
    display: grid;
    gap: var(--space-2);
    padding: var(--space-3) var(--row-pad, 0);
    border-top: 1px solid var(--border-subtle);
  }

  .options {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-4);
  }

  label,
  .inline {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
