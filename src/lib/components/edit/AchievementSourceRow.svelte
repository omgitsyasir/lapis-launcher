<script lang="ts">
  import X from 'lucide-svelte/icons/x';
  import { api, toEngineError } from '../../api';
  import type {
    AchievementFormat, AchievementSource, AchievementSourceTest,
  } from '../../achievement-types';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import SourceTestResult from './SourceTestResult.svelte';

  type Props = {
    gameId: string;
    rule: AchievementSource;
    formats: AchievementFormat[];
    index: number;
    onremove: () => void;
  };

  let { gameId, rule = $bindable(), formats, index, onremove }: Props = $props();

  let busy = $state(false);
  let result = $state<AchievementSourceTest | null>(null);
  let error = $state<EngineError | null>(null);
  let defaults = $derived(formats.find((format) => format.id === rule.format)?.defaultPaths ?? []);

  async function test(): Promise<void> {
    busy = true;
    error = null;
    result = null;
    try {
      result = await api.testAchievementSource(gameId, $state.snapshot(rule));
    } catch (caught) {
      error = toEngineError(caught);
    }
    busy = false;
  }
</script>

<li class="row">
  <div class="line">
    <select bind:value={rule.format} aria-label="Source {index + 1} format">
      {#each formats as format (format.id)}
        <option value={format.id}>{format.displayName}</option>
      {/each}
    </select>
    <input
      bind:value={rule.path}
      type="text"
      placeholder={'{InstallDir}/steam_settings/saves/*/achievements.json'}
      aria-label="Source {index + 1} path"
    />
    <Button size="sm" disabled={busy || rule.path.trim() === ''} onclick={() => void test()}>
      {busy ? 'Testing…' : 'Test'}
    </Button>
    <Button variant="ghost" size="sm" icon={X} aria-label="Remove source {index + 1}" onclick={onremove} />
  </div>
  {#if defaults.length}
    <div class="defaults">
      <span class="muted">Usual places</span>
      {#each defaults as path (path)}
        <Button size="sm" variant="ghost" class="mono" title={path} onclick={() => (rule.path = path)}>
          {path}
        </Button>
      {/each}
    </div>
  {/if}
  {#if result}
    <SourceTestResult {result} />
  {/if}
  {#if error}
    <p class="error" role="alert">{error.message} ({error.code})</p>
  {/if}
</li>

<style>
  .row {
    display: grid;
    gap: 0.5rem;
    padding: 0.625rem 0;
    border-top: 1px solid var(--border-subtle);
  }

  .line {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .line input {
    flex: 1;
    min-width: 0;
  }

  .defaults {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.25rem 0.5rem;
  }

  .defaults :global(.button) {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
