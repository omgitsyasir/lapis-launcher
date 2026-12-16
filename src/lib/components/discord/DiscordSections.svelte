<script lang="ts">
  import type { DiscordForm } from '../../discord-types';
  import ButtonsGroup from './ButtonsGroup.svelte';
  import NameGroup from './NameGroup.svelte';
  import TextGroup from './TextGroup.svelte';
  import TimerImagesGroup from './TimerImagesGroup.svelte';
  import VisibilityGroup from './VisibilityGroup.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<div class="groups">
  <section><VisibilityGroup {form} /></section>
  <section><TextGroup {form} /></section>
  <section><TimerImagesGroup {form} /></section>
  <section><ButtonsGroup {form} /></section>
  <section><NameGroup {form} /></section>
</div>

<style>
  .groups {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  /* A second group inside one section (Images, Outside games) gets the same gap. */
  section > :global(.head:not(:first-child)) {
    margin-top: var(--space-6);
  }

  section > :global(.hint) {
    margin-top: var(--space-2);
  }
</style>
