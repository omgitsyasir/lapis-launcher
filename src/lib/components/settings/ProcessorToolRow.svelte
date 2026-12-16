<script lang="ts">
  import type { ProcessorTool } from '../../processor-types';
  import Button from '../ui/Button.svelte';

  type Props = {
    tool: ProcessorTool;
    /** Games that use this tool. */
    used: number;
    confirming: boolean;
    disabled: boolean;
    onedit: () => void;
    onremove: () => void;
    onconfirm: () => void;
    oncancel: () => void;
  };

  let { tool, used, confirming, disabled, onedit, onremove, onconfirm, oncancel }: Props = $props();
</script>

<li class="row">
  <div class="info">
    <p class="name">{tool.name} <span class="mono muted">{tool.id}</span></p>
    <p class="mono muted path" title={tool.path}>{tool.path}</p>
    <p class="muted">Timeout <span class="mono">{tool.timeoutSec} s</span></p>
  </div>
  <div class="actions">
    {#if confirming}
      <p role="alert">
        Remove {tool.name}?{#if used > 0} Used by {used} {used === 1 ? 'game' : 'games'}.{/if}
      </p>
      <Button size="sm" variant="primary" {disabled} onclick={onconfirm}>Remove</Button>
      <Button size="sm" variant="ghost" onclick={oncancel}>Keep</Button>
    {:else}
      <Button size="sm" {disabled} data-focus-key="tool-edit-{tool.id}" aria-label="Edit {tool.name}" onclick={onedit}>Edit</Button>
      <Button size="sm" variant="ghost" {disabled} aria-label="Remove {tool.name}" onclick={onremove}>
        Remove
      </Button>
    {/if}
  </div>
</li>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem 1rem;
    padding: 0.875rem var(--space-4);
  }

  .row:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  .info {
    flex: 1 1 14rem;
    min-width: 0;
  }

  .name {
    font-weight: 600;
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
</style>
