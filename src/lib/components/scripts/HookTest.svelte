<script lang="ts">
  import Play from 'lucide-svelte/icons/play';
  import { hookDraftProblem, hookFromDraft, reportSummary, type HookDraft } from '../../script-draft';
  import type { Hook, ScriptReport } from '../../script-types';
  import { scripts } from '../../stores/scripts.svelte';
  import type { EngineError } from '../../types';
  import Button from '../ui/Button.svelte';
  import Pill from '../ui/Pill.svelte';
  import Notice from '../patterns/Notice.svelte';

  type Props = { gameId: string | null; hook: Hook; draft: HookDraft };

  let { gameId, hook, draft }: Props = $props();

  let running = $state(false);
  let result = $state<ScriptReport | EngineError | null>(null);

  let blocked = $derived(draft.mode === 'none' || hookDraftProblem(draft) !== null);

  async function test(): Promise<void> {
    const script = hookFromDraft($state.snapshot(draft));
    if (!script) return;
    running = true;
    result = null;
    result = await scripts.test(gameId, hook, script);
    running = false;
  }
</script>

<div class="test">
  <Button icon={Play} disabled={blocked || running} onclick={() => void test()}>
    {running ? 'Running…' : 'Test script'}
  </Button>
  <p class="muted note">Runs now, even while game scripts are turned off.</p>
  <div role="status">
    {#if result && 'code' in result}
      <Notice tone="error" error={result} />
    {:else if result}
      <p>
        {reportSummary(result)}
        {#if result.timedOut}<Pill tone="warn">Timed out</Pill>{/if}
      </p>
      {#if result.stdoutTail}<pre class="mono">{result.stdoutTail}</pre>{/if}
      {#if result.stderrTail}<pre class="mono error">{result.stderrTail}</pre>{/if}
    {/if}
  </div>
</div>

<style>
  .test {
    display: grid;
    gap: var(--space-1);
    justify-items: start;
  }

  .note {
    font-size: var(--text-sm);
  }

  pre {
    max-width: 100%;
    margin: var(--space-1) 0 0;
    padding: var(--space-2);
    overflow-x: auto;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.75);
    white-space: pre-wrap;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }
</style>
