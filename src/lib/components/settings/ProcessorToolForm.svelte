<script lang="ts">
  import { untrack } from 'svelte';
  import { api, toEngineError } from '../../api';
  import {
    checkArgs, checkName, checkOutputPattern, checkPath, checkTimeout, checkToolId, splitToolArgs,
    suggestToolId,
  } from '../../processor-logic';
  import { outputPatternHint } from '../../processor-sim';
  import type { ProcessorTool } from '../../processor-types';
  import { focusScope } from '../../focus-scope';
  import Button from '../ui/Button.svelte';
  import ProcessorArgsHelp from './ProcessorArgsHelp.svelte';

  type Props = {
    tool: ProcessorTool;
    /** An existing tool: its id is fixed, because games and the cache folder use it. */
    editing: boolean;
    /** Ids of the other tools. */
    otherIds: string[];
    busy: boolean;
    onsave: (tool: ProcessorTool) => void;
    oncancel: () => void;
  };

  let { tool, editing, otherIds, busy, onsave, oncancel }: Props = $props();

  let draft = $state<ProcessorTool>(untrack(() => ({ ...tool })));
  let idEdited = $state(untrack(() => editing));
  let touched = $state<Record<string, boolean>>({});
  let browseError = $state<string | null>(null);

  let idProblem = $derived(
    checkToolId(draft.id) ??
      (otherIds.some((id) => id.toLowerCase() === draft.id.toLowerCase())
        ? `the tool id '${draft.id}' is used twice`
        : null),
  );
  let problems = $derived({
    id: idProblem,
    name: checkName(draft.name),
    path: checkPath(draft.path),
    args: checkArgs(draft.args),
    pattern: checkOutputPattern(draft.outputPattern),
    timeout: checkTimeout(draft.timeoutSec),
  });
  let invalid = $derived(Object.values(problems).some((text) => text !== null));
  let split = $derived(splitToolArgs(draft.args));
  let patternHint = $derived(outputPatternHint(draft));
  const shown = (field: keyof typeof problems) => (touched[field] ? problems[field] : null);
  const touch = (field: string) => (touched[field] = true);

  function onname(value: string): void {
    draft.name = value;
    if (!idEdited) draft.id = suggestToolId(value);
    touch('name');
  }

  async function browse(): Promise<void> {
    browseError = null;
    try {
      const picked = await api.pickExecutable(null);
      if (picked) {
        draft.path = picked;
        touch('path');
      }
    } catch (caught) {
      browseError = toEngineError(caught).message;
    }
  }

  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== 'Escape') return;
    event.preventDefault();
    event.stopPropagation();
    oncancel();
  }

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (!invalid) onsave($state.snapshot(draft));
  }
</script>

<svelte:window {onkeydown} />

<form use:focusScope onsubmit={submit} aria-label={editing ? `Edit ${tool.name}` : 'Add a tool'}>
  <label>
    <span>Name</span>
    <input
      type="text"
      value={draft.name}
      oninput={(event) => onname(event.currentTarget.value)}
      aria-invalid={shown('name') !== null}
      aria-describedby="tool-name-problem"
    />
    <span class="problem" id="tool-name-problem">{shown('name') ?? ''}</span>
  </label>
  <label>
    <span>Id</span>
    <input
      class="mono"
      type="text"
      bind:value={draft.id}
      readonly={editing}
      oninput={() => {
        idEdited = true;
        touch('id');
      }}
      aria-invalid={shown('id') !== null}
      aria-describedby="tool-id-problem"
    />
    <span class="hint">
      {editing ? 'Games and the cache folder use the id, so it cannot change.' : 'Suggested from the name.'}
    </span>
    <span class="problem" id="tool-id-problem">{shown('id') ?? ''}</span>
  </label>
  <label>
    <span>Program path</span>
    <span class="path">
      <input
        class="mono"
        type="text"
        bind:value={draft.path}
        oninput={() => touch('path')}
        aria-invalid={shown('path') !== null}
        aria-describedby="tool-path-problem"
      />
      <Button onclick={() => void browse()}>Browse…</Button>
    </span>
    <span class="problem" id="tool-path-problem">{shown('path') ?? browseError ?? ''}</span>
  </label>
  <label>
    <span>Arguments</span>
    <input
      class="mono"
      type="text"
      bind:value={draft.args}
      oninput={() => touch('args')}
      aria-invalid={shown('args') !== null}
      aria-describedby="tool-args-problem tool-args-preview"
    />
    <span class="problem" id="tool-args-problem">{shown('args') ?? ''}</span>
    <span class="preview muted" id="tool-args-preview">
      {#if split.ok}
        {split.tokens.length} {split.tokens.length === 1 ? 'argument' : 'arguments'}:
        {#each split.tokens as token, index (index)}<code class="mono">{token === '' ? '""' : token}</code>{/each}
      {:else}
        {split.error}
      {/if}
    </span>
  </label>
  <ProcessorArgsHelp />
  <label>
    <span>Output pattern</span>
    <input
      class="mono"
      type="text"
      bind:value={draft.outputPattern}
      oninput={() => touch('pattern')}
      aria-invalid={shown('pattern') !== null}
      aria-describedby="tool-pattern-hint tool-pattern-problem"
    />
    <span class="hint" id="tool-pattern-hint">
      Relative to the work folder, and only {'{exeName}'} can be used. {'{output}'} is written to out/{'{exeName}'}.
    </span>
    {#if patternHint}<span class="hint" role="note">{patternHint}</span>{/if}
    <span class="problem" id="tool-pattern-problem">{shown('pattern') ?? ''}</span>
  </label>
  <label>
    <span>Timeout (seconds)</span>
    <input
      type="number"
      min="1"
      max="600"
      step="1"
      bind:value={draft.timeoutSec}
      oninput={() => touch('timeout')}
      aria-invalid={shown('timeout') !== null}
      aria-describedby="tool-timeout-problem"
    />
    <span class="problem" id="tool-timeout-problem">{shown('timeout') ?? ''}</span>
  </label>
  <div class="buttons">
    <Button type="submit" variant="primary" disabled={invalid || busy}>Save</Button>
    <Button variant="ghost" onclick={oncancel}>Cancel</Button>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
  }

  label {
    display: grid;
    gap: var(--space-1);
  }

  label > span:first-child {
    font-weight: 500;
  }

  .path {
    display: flex;
    gap: var(--space-2);
  }

  .path input {
    flex: 1;
    min-width: 0;
  }

  .preview {
    font-size: var(--text-sm);
  }

  .preview code {
    margin-left: var(--space-1);
    padding: 0 var(--space-1);
    border: 1px solid var(--border-subtle);
    border-radius: calc(var(--radius-base) * 0.5);
  }

  .problem {
    color: var(--status-error);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .problem:empty {
    display: none;
  }

  .buttons {
    display: flex;
    gap: var(--space-2);
  }
</style>
