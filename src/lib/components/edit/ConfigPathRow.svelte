<script lang="ts">
  import X from 'lucide-svelte/icons/x';
  import { api, toEngineError } from '../../api';
  import { configPathProblem } from '../../config-path-logic';
  import type { ConfigPathRule, ConfigPathTest } from '../../config-path-types';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Toggle from '../ui/Toggle.svelte';
  import ConfigTestResult from './ConfigTestResult.svelte';

  type Props = {
    gameId: string;
    rule: ConfigPathRule;
    index: number;
    onremove: () => void;
  };

  let { gameId, rule = $bindable(), index, onremove }: Props = $props();

  let busy = $state(false);
  let result = $state<ConfigPathTest | null>(null);
  let error = $state<EngineError | null>(null);
  let problem = $derived(rule.path.trim() === '' ? null : configPathProblem([rule]));
  // Core's answer to Test holds for the rule as it was tested; until then, or after an edit,
  // the local check is only a hint.
  let tested = $state('');
  let key = $derived(`${rule.path}\u0000${rule.snapshot}`);
  let answered = $derived((result !== null || error !== null) && tested === key);

  async function test(): Promise<void> {
    busy = true;
    error = null;
    result = null;
    tested = key;
    try {
      result = await api.testConfigPath(gameId, $state.snapshot(rule));
    } catch (caught) {
      error = toEngineError(caught);
    }
    busy = false;
  }
</script>

<li class="row">
  <div class="line">
    <input
      bind:value={rule.path}
      type="text"
      placeholder={'{InstallDir}/cfg/settings.ini'}
      aria-label="Config path {index + 1}"
    />
    <span class="snapshot">
      <Toggle
        label="Snapshot with saves"
        checked={rule.snapshot}
        onchange={(on) => (rule.snapshot = on)}
      />
      <span class="muted">Snapshot with saves</span>
    </span>
    <Button size="sm" disabled={busy || rule.path.trim() === ''} onclick={() => void test()}>
      {busy ? 'Testing…' : 'Test'}
    </Button>
    <Button variant="ghost" size="sm" icon={X} aria-label="Remove config path {index + 1}" onclick={onremove} />
  </div>
  {#if problem && !answered}
    <p class="muted">Hint: {problem.message}</p>
  {/if}
  {#if result && answered}
    <ConfigTestResult {result} />
  {/if}
  {#if error && answered}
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

  .snapshot {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    white-space: nowrap;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
