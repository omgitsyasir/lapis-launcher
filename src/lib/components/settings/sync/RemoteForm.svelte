<script lang="ts">
  import { fromInput, secretPointer, type ConfigField as Field, type SecretEdit } from '../../../config-schema';
  import type { ConfigSchema } from '../../../extension-types';
  import { advancedFields, encryptionChoice, fieldsForKind, kindName, showClientId } from '../../../remote-form-logic';
  import type { OAuthProviders, RemoteDto } from '../../../sync-types';
  import Notice from '../../patterns/Notice.svelte';
  import SettingsRow from '../../ui/SettingsRow.svelte';
  import Toggle from '../../ui/Toggle.svelte';
  import ConfigField from '../../views/ConfigField.svelte';

  type Props = {
    schema: ConfigSchema;
    kind: string;
    /** The remote being edited; `null` when adding. */
    remote: RemoteDto | null;
    oauth: OAuthProviders | null;
    name: string;
    encrypted: boolean;
    draft: Record<string, unknown>;
    secretEdits: Record<string, SecretEdit>;
    errors: Record<string, string>;
  };

  let {
    schema, kind, remote, oauth, name = $bindable(), encrypted = $bindable(),
    draft = $bindable(), secretEdits = $bindable(), errors,
  }: Props = $props();

  const fields = $derived(fieldsForKind(schema, kind));
  const advanced = $derived(advancedFields(schema, kind));
  const ownClient = $derived(showClientId(kind, oauth, typeof remote?.config.clientId === 'string'));
  const choice = $derived(encryptionChoice(schema));
  const provider = $derived(kindName(kind));

  const secretView = (field: Field) => ({
    isSet: remote?.secretsSet.includes(secretPointer(field.key)) ?? false,
    available: remote?.secretStoreAvailable ?? true,
    edit: secretEdits[field.key],
  });

  function change(field: Field, raw: string | boolean): void {
    const value = fromInput(field, raw);
    if (value === undefined) delete draft[field.key];
    else draft[field.key] = value;
  }

  function secret(field: Field, edit: SecretEdit | null): void {
    if (edit) secretEdits[field.key] = edit;
    else delete secretEdits[field.key];
  }
</script>

{#if !remote}
  <SettingsRow title="Name" description="How this appears in your list.">
    {#snippet control()}
      <input bind:value={name} maxlength="64" aria-label="Name" />
    {/snippet}
  </SettingsRow>
{/if}

{#each fields as field (field.key)}
  <ConfigField
    {field}
    value={draft[field.key]}
    error={errors[field.key] ?? null}
    secret={field.kind === 'secret' ? secretView(field) : undefined}
    onchange={(raw) => change(field, raw)}
    onsecret={(edit) => secret(field, edit)}
  />
{/each}

{#if advanced.length > 0}
  {#if ownClient}
    <details open class="advanced">
      <summary>Advanced</summary>
      <p class="hint">This build has no built-in sign-in for {provider}. Enter your own OAuth client id.</p>
      {#if kind === 'gdrive'}
        <p class="hint">Every device syncing to this Drive must use the same client id.</p>
      {/if}
      {#each advanced as field (field.key)}
        <ConfigField
          {field}
          value={draft[field.key]}
          error={errors[field.key] ?? null}
          secret={field.kind === 'secret' ? secretView(field) : undefined}
          onchange={(raw) => change(field, raw)}
          onsecret={(edit) => secret(field, edit)}
        />
      {/each}
    </details>
  {:else}
    <Notice tone="info" role="note">You sign in with {provider} in your browser. Lapis never sees your password.</Notice>
  {/if}
{/if}

{#if choice && !remote}
  <SettingsRow
    title="Encrypt with a passphrase"
    description="Your files are encrypted before they leave this device. You set the passphrase after adding."
  >
    {#snippet control()}
      <Toggle checked={encrypted} label="Encrypt with a passphrase" onchange={(next) => (encrypted = next)} />
    {/snippet}
  </SettingsRow>
  {#if !encrypted}
    <Notice tone="warn" role="note">Without a passphrase your files are stored as they are.</Notice>
  {/if}
{/if}

<style>
  .advanced {
    display: grid;
    gap: var(--space-1);
  }

  summary {
    cursor: pointer;
    font-weight: 600;
    padding: var(--space-2) 0;
  }

  .advanced p {
    margin: 0;
  }
</style>
