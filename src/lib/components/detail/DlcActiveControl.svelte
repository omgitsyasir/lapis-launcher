<script lang="ts">
  import { activeChoice, type ActiveChoice, type DlcStatus } from '../../dlc-logic';
  import { versions } from '../../stores/versions.svelte';
  import Button from '../ui/Button.svelte';

  let { gameId, name, status }: { gameId: string; name: string; status: DlcStatus } = $props();

  const CHOICES: { id: ActiveChoice; label: string }[] = [
    { id: 'auto', label: 'Auto' },
    { id: 'on', label: 'On' },
    { id: 'off', label: 'Off' },
  ];

  let current = $derived(activeChoice(status.override));
  let blocked = $derived(status.dlcId === null || versions.busy.has(gameId));

  function choose(choice: ActiveChoice): void {
    if (status.dlcId !== null) void versions.setDlcActive(gameId, status.dlcId, choice);
  }
</script>

<div
  class="control"
  role="group"
  aria-label="Active: {name}"
  title={status.dlcId === null ? 'This DLC has no id the engine can switch.' : undefined}
>
  {#each CHOICES as choice (choice.id)}
    <Button
      size="sm"
      variant="ghost"
      aria-pressed={current === choice.id}
      disabled={blocked}
      onclick={() => choose(choice.id)}
    >
      {choice.label}
    </Button>
  {/each}
</div>

<style>
  .control {
    display: inline-flex;
    gap: 0.125rem;
    margin-top: 0.5rem;
  }
</style>
