<script lang="ts">
  import { ui } from '../../stores/ui.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Button from '../ui/Button.svelte';
</script>

<div class="note">
  <Notice tone="info" role="note">
    Friends only get what you send them. Your own devices get your saves, achievements and playtime.
  </Notice>
  <Button size="sm" variant="ghost" onclick={() => (ui.friendsTab = 'devices')}>My devices</Button>
</div>

<style>
  .note {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }
</style>
