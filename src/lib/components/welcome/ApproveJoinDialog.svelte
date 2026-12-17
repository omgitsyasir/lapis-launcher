<script lang="ts">
  import { onMount } from 'svelte';
  import { requesterLabel, timeLeftText } from '../../join-approval';
  import { formatJoinCode, isCompleteJoinCode, normaliseJoinCode } from '../../join-code';
  import { joinApproval } from '../../stores/join-approval.svelte';
  import type { JoinRequestSummary } from '../../user-identity-types';
  import Dialog from '../patterns/Dialog.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';

  let { request }: { request: JoinRequestSummary } = $props();

  let dialog = $state<Dialog>();
  let field = $state<HTMLInputElement>();
  let code = $state('');
  let hint = $state<string | undefined>();
  let problem = $state<string | null>(null);
  let busy = $state(false);

  const complete = $derived(isCompleteJoinCode(code));

  onMount(() => {
    dialog?.show();
    const timer = setInterval(() => joinApproval.tick(), 500);
    return () => clearInterval(timer);
  });

  function typed(): void {
    const next = normaliseJoinCode(field?.value ?? '');
    code = next.value;
    hint = next.hint;
    problem = null;
    if (field) field.value = formatJoinCode(code);
  }

  async function approve(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!complete || busy) return;
    busy = true;
    const failure = await joinApproval.approve(code);
    busy = false;
    if (failure && !failure.ends) {
      problem = failure.message;
      field?.focus();
      field?.select();
    }
  }
</script>

<Dialog bind:this={dialog} title="A device wants to join as you" onclose={() => joinApproval.closeDialog()}>
  <form id="approve-join" onsubmit={approve}>
    <p>{requesterLabel(request)} wants to join as you.</p>
    <label>
      <span>Type the code shown on {request.name}</span>
      <input
        bind:this={field}
        class="mono"
        value={formatJoinCode(code)}
        oninput={typed}
        maxlength="11"
        autocomplete="off"
        spellcheck="false"
        placeholder="XXXXX-XXXXX"
        aria-describedby="join-code-help"
      />
    </label>
    <p id="join-code-help" class="hint" role="status">{hint ?? 'Only approve it if you started it.'}</p>
    {#if problem}<Notice tone="error" boxed>{problem}</Notice>{/if}
    <p class="muted mono" role="timer">Expires in {timeLeftText(request, joinApproval.now)}</p>
  </form>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => dialog?.close()}>Cancel</Button>
    <Button disabled={busy} onclick={() => void joinApproval.reject()}>Not me</Button>
    <Button variant="primary" type="submit" form="approve-join" disabled={!complete || busy}>Approve</Button>
  {/snippet}
</Dialog>

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  label {
    display: grid;
    gap: var(--space-1);
  }

  p {
    margin: 0;
  }
</style>
