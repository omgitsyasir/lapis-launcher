<script lang="ts">
  import type { PreviewModel } from '../../discord-types';

  let { model }: { model: PreviewModel } = $props();
</script>

<div class="member" role="group" aria-label="Member list">
  <span class="avatar" aria-hidden="true"></span>
  <div class="text">
    <strong>You</strong>
    {#if model.hidden}
      <span class="muted">Nothing shown</span>
    {:else}
      <span class="muted">{model.memberLine}</span>
    {/if}
  </div>
</div>

<style>
  .member {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }

  .avatar {
    flex-shrink: 0;
    width: 1.75rem;
    height: 1.75rem;
    border-radius: 999px;
    background: var(--bg-active);
    border: 2px solid var(--status-installed);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
