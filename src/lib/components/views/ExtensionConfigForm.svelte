<script lang="ts">
  import {
    buildValue, checkAll, fieldsOf, fromInput, initialDraft, secretState, type ConfigField as Field,
    type RawInput, type SecretEdit,
  } from '../../config-schema';
  import { extensionConfig } from '../../stores/extension-config.svelte';
  import Button from '../ui/Button.svelte';
  import ConfigField from './ConfigField.svelte';

  let { id, onsaved }: { id: string; onsaved?: () => void } = $props();

  const config = $derived(extensionConfig.get(id));
  const fields = $derived(fieldsOf(config?.schema ?? null));
  const saving = $derived(extensionConfig.saving[id] === true);
  const problems = $derived(extensionConfig.problems[id]);

  let draft = $state<Record<string, unknown>>({});
  let secretEdits = $state<Record<string, SecretEdit>>({});
  let touched = $state<Record<string, boolean>>({});
  // Engine messages of a field are hidden once the field is edited, until the next save.
  let edited = $state<Record<string, boolean>>({});

  $effect(() => {
    if (!extensionConfig.has(id)) void extensionConfig.load(id);
  });

  // A new config (read, saved, or changed elsewhere) starts the form over.
  $effect(() => {
    if (config) reset();
  });

  function reset(): void {
    draft = initialDraft(fieldsOf(config?.schema ?? null), config?.value ?? {});
    secretEdits = {};
    touched = {};
    edited = {};
  }

  // The client's own check is a hint until the engine has answered; the engine's word wins.
  const hints = $derived(checkAll(fields, draft, secretEdits));

  function editSecret(field: Field, edit: SecretEdit | null): void {
    const next = { ...secretEdits };
    if (edit === null) delete next[field.key];
    else next[field.key] = edit;
    secretEdits = next;
    touched[field.key] = true;
    edited[field.key] = true;
  }

  function shown(field: Field): string | null {
    const fromEngine = edited[field.key] ? undefined : problems?.fields[field.key];
    return fromEngine ?? (touched[field.key] ? (hints[field.key] ?? null) : null);
  }

  function change(field: Field, raw: RawInput): void {
    const next = fromInput(field, raw);
    draft = { ...draft };
    if (next === undefined) delete draft[field.key];
    else draft[field.key] = next;
    touched[field.key] = true;
    edited[field.key] = true;
  }

  async function save(): Promise<void> {
    edited = {};
    const saved = await extensionConfig.save(id, buildValue(fields, draft, config?.value ?? {}, secretEdits));
    if (saved) onsaved?.();
  }
</script>

{#if config === null}
  {#if extensionConfig.has(id)}
    <p class="muted">The settings could not be read.</p>
  {:else}
    <p class="muted">Reading settings…</p>
  {/if}
{:else}
  <form
    novalidate
    onsubmit={(event) => {
      event.preventDefault();
      void save();
    }}
  >
    {#each fields as field (field.key)}
      <ConfigField
        {field}
        value={draft[field.key]}
        error={shown(field)}
        disabled={saving}
        secret={field.kind === 'secret'
          ? {
              isSet: secretState(field, config) === 'set',
              available: config.secretStoreAvailable,
              edit: secretEdits[field.key],
            }
          : undefined}
        onchange={(raw) => change(field, raw)}
        onsecret={(edit) => editSecret(field, edit)}
      />
    {/each}
    {#if problems?.form}
      <p class="error" role="alert">{problems.form}</p>
    {/if}
    {#each problems?.other ?? [] as line (line)}
      <p class="error" role="alert">{line}</p>
    {/each}
    <div class="buttons">
      <Button variant="primary" type="submit" disabled={saving}>{saving ? 'Saving…' : 'Save'}</Button>
      <Button type="button" variant="ghost" disabled={saving} onclick={reset}>Reset</Button>
    </div>
  </form>
{/if}

<style>
  .error {
    margin: 0.5rem 0 0;
    font-size: 0.8125rem;
    color: var(--status-error);
  }

  .buttons {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.75rem;
  }
</style>
