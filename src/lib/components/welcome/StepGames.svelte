<script lang="ts">
  import { setupFlow } from '../../stores/setup-flow.svelte';
  import Button from '../ui/Button.svelte';
  import WelcomeActions from './WelcomeActions.svelte';

  let { ondone }: { ondone: () => void } = $props();

  async function add(): Promise<void> {
    await setupFlow.open(null, 'add');
    ondone();
  }
</script>

<p>
  Library folders and scanning for installed games come later, from Settings. For now you can add one game
  by hand, or skip this.
</p>
<WelcomeActions>
  <Button onclick={ondone}>Skip</Button>
  <Button variant="primary" onclick={() => void add()}>Add a game</Button>
</WelcomeActions>

<style>
  p {
    margin: 0;
  }
</style>
