<script lang="ts">
  import { getContext, type Snippet } from 'svelte';
  import type { IconComponent } from '../../icon';

  type Props = {
    title: string;
    /** One sentence saying what the setting does. */
    description?: string;
    /** Drawn in a small rounded square before the text. */
    icon?: IconComponent;
    /** Hairline under the row. Rows inside a SettingsSection are divided by the section instead. */
    divided?: boolean;
    control: Snippet;
  };

  let { title, description, icon, divided = true, control }: Props = $props();

  const inSection = getContext<boolean | undefined>('settings-section') === true;
</script>

<div class={['row', inSection ? 'sectioned' : divided && 'rule']}>
  {#if icon}
    {@const Icon = icon}
    <span class="tile" aria-hidden="true"><Icon size="1.125rem" strokeWidth={1.5} /></span>
  {/if}
  <div class="text">
    <h4>{title}</h4>
    {#if description}
      <p class="muted">{description}</p>
    {/if}
  </div>
  <div class="control">{@render control()}</div>
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.625rem 0.875rem;
    padding: 0.875rem 0;
  }

  .rule {
    border-bottom: 1px solid var(--border-subtle);
  }

  /* Inside a card: padded sides, hairline between rows, none after the last. */
  .sectioned {
    padding: 0.875rem var(--space-4);
  }

  .sectioned:not(:first-child) {
    border-top: 1px solid var(--border-subtle);
  }

  .tile {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 2.25rem;
    height: 2.25rem;
    border-radius: calc(var(--radius-base) * 1.1);
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .text {
    flex: 1 1 10rem;
    min-width: 0;
  }

  h4 {
    font-weight: 600;
  }

  p {
    font-size: 0.8125rem;
  }

  .control {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    max-width: 100%;
    margin-left: auto;
  }
</style>
