<script lang="ts">
  import { checkAll, initialDraft, type SecretEdit } from '../../../config-schema';
  import type { ConfigSchema } from '../../../extension-types';
  import {
    advancedFields, buildRemoteConfig, clientIdChanged, defaultName, encryptionChoice, fieldErrors,
    fieldsForKind, isOAuthKind, kindName, kindsFromSchema, pathsOf, showClientId,
  } from '../../../remote-form-logic';
  import { sync } from '../../../stores/sync.svelte';
  import type { RemoteDto } from '../../../sync-types';
  import type { EngineError } from '../../../types';
  import Dialog from '../../patterns/Dialog.svelte';
  import EmptyState from '../../patterns/EmptyState.svelte';
  import Notice from '../../patterns/Notice.svelte';
  import ProblemRow from '../../patterns/ProblemRow.svelte';
  import Button from '../../ui/Button.svelte';
  import RemoteForm from './RemoteForm.svelte';
  import RemoteKindStep from './RemoteKindStep.svelte';

  type Props = {
    /** A remote was added; the page continues with its sign-in or passphrase. */
    onadded: (remote: RemoteDto) => void;
  };

  let { onadded }: Props = $props();

  let dialog = $state<Dialog>();
  let extensionId = $state('');
  let schema = $state<ConfigSchema | null>(null);
  let editing = $state<RemoteDto | null>(null);
  let kind = $state<string | null>(null);
  let name = $state('');
  let encrypted = $state(true);
  let draft = $state<Record<string, unknown>>({});
  let secretEdits = $state<Record<string, SecretEdit>>({});
  let problems = $state<Record<string, string>>({});
  let error = $state<EngineError | null>(null);
  let sureAboutClient = $state(false);

  const extension = $derived(sync.remoteExtensions[0]);
  const kinds = $derived(kindsFromSchema(schema));
  const ownClient = $derived(
    kind !== null && showClientId(kind, sync.oauth, typeof editing?.config.clientId === 'string'),
  );
  /** The form's fields; without a client of its own a sign-in cannot work, so its id is required. */
  const fields = $derived(
    kind
      ? [
          ...fieldsForKind(schema, kind),
          ...(ownClient
            ? advancedFields(schema, kind).map((field) => ({ ...field, required: field.key === 'clientId' }))
            : []),
        ]
      : [],
  );
  const busy = $derived(sync.isPending('add') || (editing ? sync.isPending(`edit:${editing.remoteId}`) : false));
  const oauthKind = $derived(kind !== null && isOAuthKind(kind));

  async function load(id: string): Promise<void> {
    extensionId = id;
    schema = (await sync.schemaOf(id))?.instanceSchema ?? null;
  }

  function reset(): void {
    kind = null;
    editing = null;
    name = '';
    draft = {};
    secretEdits = {};
    problems = {};
    error = null;
    sureAboutClient = false;
  }

  export async function openNew(): Promise<void> {
    reset();
    dialog?.show();
    if (extension) await load(extension.id);
    encrypted = encryptionChoice(schema)?.fallback !== 'none';
  }

  /** Edit settings of a remote: the form on what it has now. */
  export async function openEdit(remote: RemoteDto): Promise<void> {
    reset();
    editing = remote;
    dialog?.show();
    await load(remote.extensionId);
    pick(String(remote.config.backend ?? remote.config.provider ?? ''));
  }

  function pick(id: string): void {
    kind = id;
    name = defaultName(id);
    const own = [...fieldsForKind(schema, id), ...advancedFields(schema, id)];
    draft = initialDraft(own, editing?.config ?? {});
    problems = {};
    error = null;
  }

  function place(failed: EngineError): void {
    error = failed;
    problems = fieldErrors(pathsOf(failed), fields);
  }

  /** An edit keeps the encryption it has; a new remote takes the switch, on by default. */
  function encryptionValue(current: Record<string, unknown> | undefined): string | null {
    if (current) return typeof current.encryption === 'string' ? current.encryption : null;
    const choice = encryptionChoice(schema);
    if (!choice) return null;
    return encrypted ? (choice.options.find((item) => item !== 'none') ?? choice.fallback) : 'none';
  }

  async function submit(event?: SubmitEvent): Promise<void> {
    event?.preventDefault();
    if (!kind) return;
    problems = checkAll(fields, draft, secretEdits);
    if (Object.keys(problems).length > 0) return;
    if (editing && !sureAboutClient && clientIdChanged(editing.config.clientId, draft.clientId)) {
      sureAboutClient = true;
      return;
    }
    const current = editing?.config;
    const config = buildRemoteConfig({ kind, fields, draft, secretEdits, current, encryption: encryptionValue(current) });
    if (editing) {
      const failed = await sync.updateRemote(editing.remoteId, config);
      if (failed) return place(failed);
      dialog?.close();
      return;
    }
    const { remote, error: failed } = await sync.addRemote(extensionId, config, name);
    if (failed) return place(failed);
    dialog?.close();
    if (remote) onadded(remote);
  }

  const submitLabel = $derived(
    editing ? 'Save' : oauthKind && kind ? `Sign in with ${kindName(kind)}` : 'Add',
  );
</script>

<Dialog
  bind:this={dialog}
  size="lg"
  title={editing ? `Edit ${editing.name}` : 'Add cloud or folder'}
  lede={kind && !editing ? kindName(kind) : undefined}
  onclose={reset}
>
  {#if !editing && !extension}
    <EmptyState text="Install a remote extension (Lapis Remote Store) to sync through a cloud drive or a folder." />
    <div><Button onclick={() => { dialog?.close(); sync.openExtensions(); }}>Open Extensions</Button></div>
  {:else if !schema}
    {#if sync.errors[`schema:${extensionId}`]}
      {@const failed = sync.errors[`schema:${extensionId}`]}
      <ProblemRow message={failed.message} code={failed.code} />
    {:else}
      <EmptyState text="Loading…" status />
    {/if}
  {:else if kind === null}
    <RemoteKindStep {kinds} onpick={pick} />
  {:else if sureAboutClient}
    <Notice tone="warn" boxed>You will sign in again. Files written with the old client id are no longer visible.</Notice>
  {:else}
    <form id="remote-form" onsubmit={submit}>
      <RemoteForm
        {schema}
        {kind}
        remote={editing}
        oauth={sync.oauth}
        bind:name
        bind:encrypted
        bind:draft
        bind:secretEdits
        errors={problems}
      />
    </form>
    {#if error}<ProblemRow message={error.message} code={error.code} />{/if}
  {/if}
  {#snippet footer()}
    {#if kind !== null && !editing && !sureAboutClient}
      <Button variant="ghost" onclick={() => (kind = null)}>Back</Button>
    {/if}
    <Button variant="ghost" onclick={() => (sureAboutClient ? (sureAboutClient = false) : dialog?.close())}>
      {sureAboutClient ? 'Back' : 'Cancel'}
    </Button>
    {#if kind !== null}
      <Button
        variant="primary"
        type={sureAboutClient ? 'button' : 'submit'}
        form={sureAboutClient ? undefined : 'remote-form'}
        disabled={busy}
        onclick={sureAboutClient ? () => void submit() : undefined}
      >
        {sureAboutClient ? 'Continue' : submitLabel}
      </Button>
    {/if}
  {/snippet}
</Dialog>
