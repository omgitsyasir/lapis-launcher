<script lang="ts">
  import type { IconComponent } from '../../icon';

  type Props = {
    icon: IconComponent;
    label: string;
    count?: number;
    active?: boolean;
    onclick: () => void;
  };

  let { icon: Icon, label, count, active = false, onclick }: Props = $props();
</script>

<button type="button" class="item" aria-current={active ? 'page' : undefined} {onclick}>
  <Icon size="1rem" strokeWidth={1.5} aria-hidden="true" />
  <span class="label">{label}</span>
  {#if count !== undefined}
    <span class="count mono">{count}</span>
  {/if}
</button>

<style>
  .item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 0.625rem;
    width: 100%;
    padding: 0.4375rem 0.625rem;
    border: 1px solid transparent;
    border-radius: calc(var(--radius-base) * 0.75);
    color: var(--text-secondary);
    text-align: left;
  }

  .item:hover {
    background: var(--bg-hover);
    color: var(--text-primary);
  }

  .item[aria-current='page'] {
    background: var(--bg-active);
    border-color: transparent;
    color: var(--text-primary);
  }

  .item[aria-current='page']::before {
    content: '';
    position: absolute;
    left: 0;
    top: 0.5rem;
    bottom: 0.5rem;
    width: 3px;
    border-radius: 999px;
    background: var(--active-bar);
  }

  .item[aria-current='page'] .count {
    background: var(--accent-soft);
    color: var(--text-primary);
  }

  .item[aria-current='page'] :global(svg) {
    color: var(--accent);
  }

  .label {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .count {
    padding: 0 0.4375rem;
    border-radius: 999px;
    background: var(--bg-hover);
    color: var(--text-muted);
    font-size: 0.6875rem;
  }
</style>
