<script lang="ts">
  import MessageSquare from 'lucide-svelte/icons/message-square';
  import MonitorSmartphone from 'lucide-svelte/icons/monitor-smartphone';
  import Users from 'lucide-svelte/icons/users';
  import { friends } from '../../stores/friends.svelte';
  import { sync } from '../../stores/sync.svelte';
  import { ui } from '../../stores/ui.svelte';
  import { openDiscordSettings } from '../settings/section-requests.svelte';
  import IconTile from '../patterns/IconTile.svelte';
  import Button from '../ui/Button.svelte';
  import WelcomeActions from './WelcomeActions.svelte';

  let { ondone }: { ondone: () => void } = $props();

  /** Each row ends the wizard and goes where its setup lives. */
  function go(open: () => void): void {
    ondone();
    open();
  }
</script>

<div class="choices">
  <button type="button" onclick={() => go(openDiscordSettings)}>
    <IconTile icon={MessageSquare} tone="violet" value="Discord" label="Show what you play on your Discord profile." />
  </button>
  <button type="button" onclick={() => go(() => sync.openSettings())}>
    <IconTile icon={MonitorSmartphone} tone="teal" value="Sync" label="Add a cloud or folder to keep devices in step." />
  </button>
  {#if friends.availability !== 'later'}
    <button type="button" onclick={() => go(() => ui.go({ kind: 'friends' }))}>
      <IconTile icon={Users} tone="pink" value="Friends" label="Invite friends with a link or code." />
    </button>
  {/if}
</div>
<WelcomeActions>
  <Button variant="primary" onclick={ondone}>Finish</Button>
</WelcomeActions>

<style>
  .choices {
    display: grid;
    gap: var(--space-2);
  }

  button {
    display: block;
    width: 100%;
    padding: 0;
    border-radius: var(--radius-base);
    text-align: left;
  }

  button:hover :global(.tile) {
    background: var(--bg-hover);
    border-color: var(--border-strong);
  }
</style>
