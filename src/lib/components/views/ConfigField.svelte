<script lang="ts">
  import { display, type ConfigField, type RawInput } from '../../config-schema';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';

  type Props = {
    field: ConfigField;
    value: unknown;
    error?: string | null;
    disabled?: boolean;
    onchange: (raw: RawInput) => void;
  };

  let { field, value, error = null, disabled = false, onchange }: Props = $props();

  const described = $derived(field.description ?? undefined);
  const invalid = $derived(error ? true : undefined);
  const text = (event: Event) => (event.currentTarget as HTMLInputElement | HTMLSelectElement).value;
</script>

<SettingsRow title={field.title} description={described}>
  {#snippet control()}
    {#if field.kind === 'secret'}
      <input
        type="password"
        autocomplete="off"
        spellcheck="false"
        value={display(value)}
        {disabled}
        aria-label={field.title}
        aria-invalid={invalid}
        placeholder="Not stored by Lapis"
        oninput={(event) => onchange(text(event))}
      />
    {:else if field.kind === 'select'}
      <select
        value={display(value)}
        {disabled}
        aria-label={field.title}
        aria-invalid={invalid}
        onchange={(event) => onchange(text(event))}
      >
        {#if !field.required}
          <option value="">Not set</option>
        {/if}
        {#each field.options as option (String(option))}
          <option value={String(option)}>{String(option)}</option>
        {/each}
      </select>
    {:else if field.kind === 'toggle'}
      <Toggle checked={value === true} label={field.title} {disabled} onchange={(next) => onchange(next)} />
    {:else if field.kind === 'number'}
      <input
        type="number"
        value={display(value)}
        min={field.min ?? undefined}
        max={field.max ?? undefined}
        step={field.integer ? 1 : 'any'}
        {disabled}
        aria-label={field.title}
        aria-invalid={invalid}
        oninput={(event) => onchange(text(event))}
      />
    {:else if field.kind === 'text'}
      <input
        type="text"
        value={display(value)}
        pattern={field.pattern ?? undefined}
        minlength={field.minLength ?? undefined}
        maxlength={field.maxLength ?? undefined}
        {disabled}
        aria-label={field.title}
        aria-invalid={invalid}
        oninput={(event) => onchange(text(event))}
      />
    {:else}
      <span class="muted">Edit not supported here</span>
    {/if}
  {/snippet}
</SettingsRow>
{#if field.kind === 'secret'}
  <p class="hint muted">Not stored by Lapis; handed to the extension when it supports setup.</p>
{/if}
{#if error}
  <p class="error" role="alert">{field.title}: {error}</p>
{/if}

<style>
  .hint,
  .error {
    margin: 0.25rem 0 0;
    font-size: 0.8125rem;
  }

  .error {
    color: var(--status-error);
  }
</style>
