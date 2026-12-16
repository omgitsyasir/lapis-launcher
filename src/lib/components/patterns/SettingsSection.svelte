<script lang="ts">
  import { setContext, type Snippet } from 'svelte';
  import Card from '../ui/Card.svelte';

  type Props = { title: string; description?: string; children: Snippet };

  let { title, description, children }: Props = $props();

  // Tells SettingsRow to draw its own hairline between siblings.
  setContext('settings-section', true);
</script>

<section>
  <h3 class="label">{title}</h3>
  {#if description}<p class="hint">{description}</p>{/if}
  <Card padded={false}>{@render children()}</Card>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-bottom: var(--space-5);
  }

  .label {
    margin: 0;
    font-size: var(--text-label);
    font-weight: 650;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .hint {
    margin: 0;
  }
</style>
