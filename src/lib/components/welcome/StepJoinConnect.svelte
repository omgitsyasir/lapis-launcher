<script lang="ts">
  import Cloud from 'lucide-svelte/icons/cloud';
  import Link from 'lucide-svelte/icons/link';
  import { identityErrorText } from '../../join-code';
  import { userIdentity } from '../../stores/user-identity.svelte';
  import type { JoinRequest } from '../../user-identity-types';
  import AddDeviceDialog from '../settings/sync/AddDeviceDialog.svelte';
  import AddRemoteDialog from '../settings/sync/AddRemoteDialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
  import WelcomeActions from './WelcomeActions.svelte';

  type Props = {
    onsent: (request: JoinRequest) => void;
    onback: () => void;
    /** A refusal that sends the user back to the first step (`join.tooMany`). */
    ontoomany: (message: string) => void;
  };

  let { onsent, onback, ontoomany }: Props = $props();

  let device = $state<AddDeviceDialog>();
  let remote = $state<AddRemoteDialog>();
  let busy = $state(false);
  let problem = $state<string | null>(null);

  async function send(): Promise<void> {
    busy = true;
    problem = null;
    const { request, error } = await userIdentity.beginJoin();
    busy = false;
    if (request) return onsent(request);
    if (!error) return;
    if (error.code === 'join.tooMany') ontoomany(identityErrorText(error));
    else problem = identityErrorText(error);
  }
</script>

<p>
  Your other devices approve this one through the sync you already have. Connect this device to them
  first, with a code from the other device or a cloud or folder you both use.
</p>
<div class="row">
  <Button icon={Link} onclick={() => device?.open()}>Add my device</Button>
  <Button icon={Cloud} onclick={() => void remote?.openNew()}>Add cloud or folder</Button>
</div>
{#if problem}<Notice tone="error" boxed>{problem}</Notice>{/if}
<WelcomeActions>
  <Button variant="ghost" disabled={busy} onclick={onback}>Back</Button>
  <Button variant="primary" disabled={busy} onclick={() => void send()}>
    {busy ? 'Sending…' : 'Send join request'}
  </Button>
</WelcomeActions>
<AddDeviceDialog bind:this={device} />
<AddRemoteDialog bind:this={remote} onadded={() => undefined} />

<style>
  p {
    margin: 0;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
