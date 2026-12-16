<script lang="ts">
  import type { Wizard } from '../../stores/wizard.svelte';
  import Button from '../ui/Button.svelte';

  let { wiz }: { wiz: Wizard } = $props();

  let last = $derived(wiz.step === 'review');
  let nothing = $derived(
    wiz.mode === 'existing' && wiz.plan.summary.length === 1 && wiz.plan.summary[0] === 'Nothing to change',
  );
  let label = $derived(
    wiz.busy === 'applying' ? 'Applying…'
      : wiz.busy === 'adding' ? 'Adding…'
        : wiz.step === 'add' ? 'Add game'
          : last ? (wiz.mode === 'add' && wiz.plan.summary[0] === 'Nothing to change' ? 'Finish' : 'Apply')
            : 'Next',
  );
  let blocked = $derived(wiz.advance.ok ? null : wiz.advance.reason);
  let working = $derived(wiz.busy === 'applying' || wiz.busy === 'adding');
</script>

{#if blocked && wiz.busy === null}
  <p class="hint reason" id="wizard-reason" role="status">{blocked}</p>
{/if}
<Button variant="ghost" disabled={working} onclick={() => wiz.cancel()}>Cancel</Button>
{#if wiz.mode === 'existing' && wiz.step !== 'folder'}
  <Button disabled={working} onclick={() => wiz.skip()}>Skip auto-detect</Button>
{/if}
{#if wiz.canBack}
  <Button onclick={() => wiz.back()}>Back</Button>
{/if}
<Button
  variant="primary"
  disabled={wiz.busy !== null || blocked !== null || (last && nothing)}
  aria-describedby={blocked ? 'wizard-reason' : undefined}
  onclick={() => void wiz.next()}
>
  {label}
</Button>

<style>
  /* The footer row wraps, so the reason sits above the buttons. */
  .reason {
    flex-basis: 100%;
    text-align: end;
  }
</style>
