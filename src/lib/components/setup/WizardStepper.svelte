<script lang="ts">
  import { STEP_LABELS, type StepId } from '../../wizard-steps';

  let { steps, current }: { steps: StepId[]; current: StepId } = $props();

  let at = $derived(steps.indexOf(current));
</script>

<ol aria-label="Steps">
  {#each steps as step, i (step)}
    <li class:done={i < at} aria-current={step === current ? 'step' : undefined}>
      <span class="num">{i + 1}</span>
      <span>{STEP_LABELS[step]}</span>
    </li>
  {/each}
</ol>

<style>
  ol {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-sm);
    color: var(--text-muted);
  }

  li {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .num {
    display: inline-grid;
    place-items: center;
    width: 1.25rem;
    height: 1.25rem;
    border: 1px solid var(--border-subtle);
    border-radius: 999px;
    font-variant-numeric: tabular-nums;
  }

  .done {
    color: var(--text-primary);
  }

  li[aria-current='step'] {
    color: var(--text-primary);
    font-weight: 600;
  }

  li[aria-current='step'] .num {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-fg);
  }
</style>
