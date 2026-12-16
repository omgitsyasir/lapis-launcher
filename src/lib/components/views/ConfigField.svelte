<script lang="ts">
  import {
    display, type ConfigField, type RawInput, type SecretEdit, type SecretView,
  } from '../../config-schema';
  import Button from '../ui/Button.svelte';
  import SettingsRow from '../ui/SettingsRow.svelte';
  import Toggle from '../ui/Toggle.svelte';

  type Props = {
    field: ConfigField;
    value: unknown;
    error?: string | null;
    disabled?: boolean;
    secret?: SecretView;
    onchange: (raw: RawInput) => void;
    /** A typed value, a clear, or `null` for no edit. */
    onsecret?: (edit: SecretEdit | null) => void;
  };

  let { field, value, error = null, disabled = false, secret, onchange, onsecret }: Props = $props();

  const clearing = $derived(secret?.edit?.kind === 'clear');
  const locked = $derived(disabled || secret?.available === false);
  const status = $derived(clearing ? 'Will be cleared on Save' : secret?.isSet ? 'Set' : 'Not set');
  const typed = $derived(secret?.edit?.kind === 'set' ? secret.edit.value : '');
  const hint = $derived(
    secret?.available === false
      ? "The system keychain is unavailable, so secrets can't be set or cleared here."
      : 'Stored in the system keychain, never in Lapis files.',
  );

  const described = $derived(field.description ?? undefined);
  const invalid = $derived(error ? true : undefined);
  const text = (event: Event) => (event.currentTarget as HTMLInputElement | HTMLSelectElement).value;
</script>

<SettingsRow title={field.title} description={described}>
  {#snippet control()}
    {#if field.kind === 'secret'}
      <div class="secret">
        <span class="status muted" data-testid="secret-status">{status}</span>
        <input
          type="password"
          autocomplete="off"
          spellcheck="false"
          value={typed}
          disabled={locked || clearing}
          aria-label={field.title}
          aria-invalid={invalid}
          placeholder={secret?.isSet ? 'Leave empty to keep the stored key' : 'Not set'}
          oninput={(event) => {
            const next = text(event);
            onsecret?.(next === '' ? null : { kind: 'set', value: next });
          }}
        />
        {#if secret?.isSet}
          <Button
            variant="ghost"
            size="sm"
            disabled={locked}
            onclick={() => onsecret?.(clearing ? null : { kind: 'clear' })}
          >
            {clearing ? 'Undo clear' : 'Clear'}
          </Button>
        {/if}
      </div>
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
  <p class="hint muted">{hint}</p>
{/if}
{#if error}
  <p class="error" role="alert">{field.title}: {error}</p>
{/if}

<style>
  .secret {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .status {
    font-size: 0.8125rem;
    white-space: nowrap;
  }

  .hint,
  .error {
    margin: 0.25rem 0 0;
    font-size: 0.8125rem;
  }

  .error {
    color: var(--status-error);
  }
</style>
