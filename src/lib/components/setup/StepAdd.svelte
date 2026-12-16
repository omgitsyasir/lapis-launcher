<script lang="ts">
  import type { Wizard } from '../../stores/wizard.svelte';

  let { wiz }: { wiz: Wizard } = $props();
</script>

<p>Ready to add this game to your library.</p>
<dl>
  <dt>Title</dt>
  <dd>{wiz.title}</dd>
  <dt>Folder</dt>
  <dd class="mono">{wiz.installDir}</dd>
  <dt>Store link</dt>
  <dd class="mono">{wiz.canonicalId || 'none (local game)'}</dd>
</dl>
<p class="hint">
  Adding creates the game. After this the wizard continues with save locations; cancelling then keeps the game.
</p>

<style>
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--space-1) var(--space-4);
    margin: 0;
  }

  dt {
    color: var(--text-muted);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
