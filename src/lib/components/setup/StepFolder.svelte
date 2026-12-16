<script lang="ts">
  import FolderOpen from 'lucide-svelte/icons/folder-open';
  import type { Wizard } from '../../stores/wizard.svelte';
  import Button from '../ui/Button.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

<p class="hint">Pick the folder the game is already installed in. Nothing in it is changed.</p>
<label>
  Game folder
  <span class="pick">
    <input bind:value={wiz.installDir} type="text" placeholder="C:\Games\My Game" />
    <Button icon={FolderOpen} onclick={() => void wiz.browse()}>Browse</Button>
  </span>
</label>
<label>
  Title
  <input bind:value={wiz.title} type="text" />
</label>

<style>
  label {
    display: grid;
    gap: var(--space-2);
  }

  .pick {
    display: flex;
    gap: var(--space-2);
  }

  .pick input {
    flex: 1;
    min-width: 0;
  }
</style>
