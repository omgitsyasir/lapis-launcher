<script lang="ts" generics="K extends DiscordKey">
  import type { Snippet } from 'svelte';
  import { describeValue, OPTIONS } from '../../discord-options';
  import { isOverridden } from '../../discord-overrides';
  import type { DiscordForm, DiscordKey, DiscordSettings } from '../../discord-types';
  import Button from '../ui/Button.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import { OPTION_ICONS } from './option-icons';

  type Props = {
    form: DiscordForm;
    option: K;
    /** The control for the value in force; `set` changes it. */
    children: Snippet<[DiscordSettings[K], (value: DiscordSettings[K]) => void]>;
    /** The control takes a whole line under the title. */
    wide?: boolean;
  };

  let { form, option, children, wide = false }: Props = $props();

  const info = $derived(OPTIONS[option]);
  const own = $derived(form.mode === 'game' && isOverridden(form.overrides, option));
  const inherited = $derived(form.mode === 'game' && !own);
  const set = (value: DiscordSettings[K]) => form.set(option, value);
</script>

<SettingsRow title={info.label} icon={OPTION_ICONS[option]} description={info.hint}>
  {#snippet control()}
    <div class={['control', wide && 'wide']}>
      {#if inherited}
        <span class="muted inherited">Default: {describeValue(option, form.defaults)}</span>
        <Button size="sm" aria-label="Customise {info.label}" onclick={() => set(structuredClone($state.snapshot(form.defaults[option])) as DiscordSettings[K])}>
          Customise
        </Button>
      {:else}
        {@render children(form.settings[option], set)}
        {#if own}
          <Button size="sm" variant="ghost" aria-label="Reset {info.label} to default" onclick={() => form.reset(option)}>Reset to default</Button>
        {/if}
      {/if}
    </div>
  {/snippet}
</SettingsRow>

<style>
  .control {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    max-width: 100%;
  }

  .wide {
    flex: 1 1 100%;
    width: 100%;
  }

  .inherited {
    font-size: var(--text-sm);
  }
</style>
