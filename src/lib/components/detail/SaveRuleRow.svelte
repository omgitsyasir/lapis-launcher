<script lang="ts">
  import X from 'lucide-svelte/icons/x';
  import type { Os, SavePathRule } from '../../edit-types';
  import Button from '../ui/Button.svelte';
  import Toggle from '../ui/Toggle.svelte';

  type Props = { rule: SavePathRule; index: number; onremove: () => void };

  let { rule = $bindable(), index, onremove }: Props = $props();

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
</li>

<style>
  .row {
    display: grid;
    gap: 0.5rem;
    padding: 0.625rem 0;
    border-top: 1px solid var(--border-subtle);
  }

  .options {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 0.875rem;
  }

  label,
  .inline {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
  }

  input[type='checkbox'] {
    accent-color: var(--accent);
  }
</style>
