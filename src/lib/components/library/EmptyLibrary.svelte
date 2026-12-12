<script lang="ts">
  import type { IconComponent } from '../../icon';
  import Card from '../ui/Card.svelte';

  type Props = { icon: IconComponent; heading: string; text: string };

  let { icon: Icon, heading, text }: Props = $props();
</script>

<Card>
  <div class="empty">
    <Icon size="2.5rem" strokeWidth={1.25} aria-hidden="true" />
    <h2>{heading}</h2>
    <p class="muted">{text}</p>
  </div>
</Card>

<style>
  .empty {
    display: grid;
    justify-items: center;
    gap: 0.625rem;
    padding: 2.5rem 1rem;
    text-align: center;
  }
</style>
