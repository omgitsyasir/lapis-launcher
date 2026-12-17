<script lang="ts">
  import KeyRound from 'lucide-svelte/icons/key-round';
  import MonitorSmartphone from 'lucide-svelte/icons/monitor-smartphone';
  import Sparkles from 'lucide-svelte/icons/sparkles';
  import type { WelcomePath } from '../../stores/user-identity.svelte';
  import IconTile from '../patterns/IconTile.svelte';

  let { onpick }: { onpick: (path: WelcomePath) => void } = $props();
</script>

<div class="choices">
  <button type="button" onclick={() => onpick('new')}>
    <IconTile icon={Sparkles} tone="amber" value="I'm new to Lapis" label="Make your identity on this device." />
  </button>
  <button type="button" onclick={() => onpick('join')}>
    <IconTile
      icon={MonitorSmartphone}
      tone="teal"
      value="I use Lapis on another device"
      label="Join the identity you already have."
    />
  </button>
  <button type="button" onclick={() => onpick('restore')}>
    <IconTile
      icon={KeyRound}
      tone="violet"
      value="Restore from a recovery kit"
      label="When none of your other devices is within reach."
    />
  </button>
</div>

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
