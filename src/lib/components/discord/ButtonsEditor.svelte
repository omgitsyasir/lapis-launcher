<script lang="ts">
  import { untrack } from 'svelte';
  import { buttonNeeds, savedButtons } from '../../discord-complete';
  import { BUTTON_CHOICES } from '../../discord-options';
  import type { ButtonChoice, DiscordSettings } from '../../discord-types';
  import ChoiceSelect from './ChoiceSelect.svelte';

  type Props = { buttons: DiscordSettings['buttons']; onchange: (buttons: DiscordSettings['buttons']) => void };

  let { buttons, onchange }: Props = $props();

  // An unfinished custom button stays here, with a hint, but is saved as "none".
  let rows = $state<DiscordSettings['buttons']>([{ kind: 'none' }, { kind: 'none' }]);
  $effect(() => {
    const given = $state.snapshot(buttons) as DiscordSettings['buttons'];
    if (JSON.stringify(savedButtons(untrack(() => $state.snapshot(rows) as DiscordSettings['buttons']))) !== JSON.stringify(given)) {
      rows = structuredClone(given);
    }
  });
  const edit = (slot: 0 | 1, next: ButtonChoice) => {
    rows = slot === 0 ? [next, rows[1]] : [rows[0], next];
    onchange(savedButtons(rows));
  };
  const slots = [0, 1] as const;
</script>

<div class="slots">
  {#each slots as slot (slot)}
    {@const choice = rows[slot]}
    <div class="slot">
      <span class="muted">Button {slot + 1}</span>
      <ChoiceSelect
        label="Button {slot + 1}"
        value={choice.kind}
        choices={BUTTON_CHOICES}
        onchange={(kind) => edit(slot, kind === 'custom' ? { kind, label: choice.label ?? '', url: choice.url ?? '' } : { kind })}
      />
      {#if choice.kind === 'custom'}
        <input
          type="text"
          maxlength="32"
          placeholder="Label"
          aria-label="Button {slot + 1} label"
          value={choice.label ?? ''}
          oninput={(event) => edit(slot, { ...choice, label: event.currentTarget.value })}
        />
        <input
          type="url"
          class="url"
          maxlength="512"
          placeholder="https://"
          aria-label="Button {slot + 1} URL"
          value={choice.url ?? ''}
          oninput={(event) => edit(slot, { ...choice, url: event.currentTarget.value })}
        />
      {/if}
      {#if buttonNeeds(choice, slot)}<p class="hint need" role="status">{buttonNeeds(choice, slot)}</p>{/if}
    </div>
  {/each}
</div>

<style>
  .slots {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    width: 100%;
  }

  .slot {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .slot > span {
    min-width: 4.5rem;
  }

  .need {
    flex-basis: 100%;
    margin-left: 5.25rem;
  }

  .url {
    flex: 1 1 10rem;
    min-width: 0;
  }
</style>
