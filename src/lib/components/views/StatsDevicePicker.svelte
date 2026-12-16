<script lang="ts">
  import { deviceChoices } from '../../playtime-map';
  import { sync } from '../../stores/sync.svelte';

  /** The device whose playtime is shown; `null` is every device. */
  let { value = $bindable(null) }: { value: string | null } = $props();

  let choices = $derived(deviceChoices(sync.devices));
</script>

{#if choices.length}
  <label class="picker">
    <span class="muted">Device</span>
    <select
      value={value ?? ''}
      onchange={(event) => (value = event.currentTarget.value || null)}
    >
      {#each choices as choice (choice.id ?? '')}
        <option value={choice.id ?? ''}>{choice.label}</option>
      {/each}
    </select>
  </label>
{/if}

<style>
  .picker {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
  }
</style>
