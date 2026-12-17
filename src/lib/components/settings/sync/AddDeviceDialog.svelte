<script lang="ts">
  import Keyboard from 'lucide-svelte/icons/keyboard';
  import QrCode from 'lucide-svelte/icons/qr-code';
  import { deviceLabel } from '../../../device-label';
  import type { DeviceLinkResult } from '../../../p2p-types';
  import { p2p } from '../../../stores/p2p.svelte';
  import { sync } from '../../../stores/sync.svelte';
  import Dialog from '../../patterns/Dialog.svelte';
  import Notice from '../../patterns/Notice.svelte';
  import Button from '../../ui/Button.svelte';
  import DeviceCodeStep from './DeviceCodeStep.svelte';
  import DeviceEnterStep from './DeviceEnterStep.svelte';

  type Step = 'choose' | 'show' | 'enter' | 'done';

  let dialog = $state<Dialog>();
  let step = $state<Step>('choose');
  let confirming = $state(false);
  let result = $state<{ message: string; missingSync: boolean; unfinished: boolean } | null>(null);

  export function open(): void {
    step = 'choose';
    confirming = false;
    result = null;
    dialog?.show();
  }

  function finish(message: string, link?: DeviceLinkResult): void {
    result = {
      message,
      missingSync: link?.syncExtension === 'missing',
      unfinished: link ? !link.promoted : false,
    };
    step = 'done';
    void sync.readDevices();
  }

  function linked(link: DeviceLinkResult): void {
    finish(link.promoted ? `Linked ${deviceLabel(link.device.name, link.device.deviceId)}.` : `Paired with ${deviceLabel(link.device.name, link.device.deviceId)}.`, link);
  }

  function toP2p(): void {
    dialog?.close();
    p2p.openSettings();
  }

  function toExtensions(): void {
    dialog?.close();
    sync.openExtensions();
  }
</script>

<Dialog
  bind:this={dialog}
  size="md"
  title="Add my device"
  lede="Link another computer or handheld that is yours."
  onclose={() => {
    step = 'choose';
    confirming = false;
  }}
>
  {#if step === 'choose' && !p2p.running}
    <Notice tone="info" boxed>
      Linking devices uses peer-to-peer, which is off. Turn it on in Settings, then add your device.
    </Notice>
  {:else if step === 'choose'}
    <div class="choices">
      <button type="button" class="choice" onclick={() => (step = 'show')}>
        <QrCode size="1.25rem" strokeWidth={1.5} aria-hidden="true" />
        <span>
          <b>Show a code on this device</b>
          <span class="hint">Then enter it on the other device.</span>
        </span>
      </button>
      <button type="button" class="choice" onclick={() => (step = 'enter')}>
        <Keyboard size="1.25rem" strokeWidth={1.5} aria-hidden="true" />
        <span>
          <b>Enter a code from the other device</b>
          <span class="hint">The other device shows the code.</span>
        </span>
      </button>
    </div>
  {:else if step === 'show'}
    <DeviceCodeStep onlinked={(message) => finish(message)} />
  {:else if step === 'enter'}
    <DeviceEnterStep onlinked={linked} bind:confirming />
  {:else if result}
    <p role="status">{result.message}</p>
    {#if result.unfinished}
      <Notice tone="warn" boxed>Linking did not finish. Use Finish linking in the device list.</Notice>
    {/if}
    {#if result.missingSync}
      <Notice tone="info" boxed>
        Linked. Install Lapis P2P Sync in Extensions to start syncing between them.
      </Notice>
    {/if}
  {/if}
  {#snippet footer()}
    {#if step === 'show' || (step === 'enter' && !confirming)}
      <Button variant="ghost" onclick={() => {
          step = 'choose';
          confirming = false;
        }}>Back</Button>
    {/if}
    {#if step === 'choose' && !p2p.running}
      <Button onclick={toP2p}>Open P2P settings</Button>
    {/if}
    {#if step === 'done' && result?.missingSync}
      <Button onclick={toExtensions}>Open Extensions</Button>
    {/if}
    <Button variant={step === 'done' ? 'primary' : 'ghost'} onclick={() => dialog?.close()}>
      {step === 'done' ? 'Done' : 'Cancel'}
    </Button>
  {/snippet}
</Dialog>

<style>
  .choices {
    display: grid;
    gap: var(--space-2);
  }

  .choice {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
    text-align: left;
  }

  .choice:hover {
    background: var(--bg-hover);
    border-color: var(--border-strong);
  }

  .choice span {
    display: grid;
    gap: var(--space-1);
  }

  p {
    margin: 0;
  }
</style>
