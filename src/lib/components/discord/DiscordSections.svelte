<script lang="ts">
  import { GROUP_TITLES, GROUPS, optionsOf, type DiscordGroup } from '../../discord-options';
  import type { DiscordForm } from '../../discord-types';
  import SettingsSection from '../patterns/SettingsSection.svelte';
  import AdvancedGroup from './AdvancedGroup.svelte';
  import CardGroup from './CardGroup.svelte';
  import HideGroup from './HideGroup.svelte';
  import NameGroup from './NameGroup.svelte';
  import OutsideGroup from './OutsideGroup.svelte';
  import RulesGroup from './RulesGroup.svelte';
  import TextGroup from './TextGroup.svelte';
  import TimerImagesGroup from './TimerImagesGroup.svelte';
  import VisibilityGroup from './VisibilityGroup.svelte';

  let { form }: { form: DiscordForm } = $props();

  // A section with no options for this mode (Rules or Outside games for one game) is not shown.
  const shown = $derived(GROUPS.filter((group) => optionsOf(group, form.mode).length > 0));

  const note = (group: DiscordGroup) =>
    group === 'advanced' && form.mode === 'defaults'
      ? 'A game can carry its own Discord application id in Edit Game.'
      : undefined;
</script>

{#each shown as group (group)}
  <SettingsSection title={GROUP_TITLES[group]} description={note(group)}>
    {#if group === 'visibility'}
      <VisibilityGroup {form} />
    {:else if group === 'hide'}
      <HideGroup {form} />
    {:else if group === 'rules'}
      <RulesGroup {form} />
    {:else if group === 'card'}
      <CardGroup {form} />
    {:else if group === 'status'}
      <TextGroup {form} />
    {:else if group === 'imagesTimer'}
      <TimerImagesGroup {form} />
    {:else if group === 'name'}
      <NameGroup {form} />
    {:else if group === 'advanced'}
      <AdvancedGroup {form} />
    {:else}
      <OutsideGroup {form} />
    {/if}
  </SettingsSection>
{/each}
