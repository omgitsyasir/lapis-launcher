<script lang="ts">
  import type { DiscordForm } from '../../discord-types';
  import RulesEditor from './RulesEditor.svelte';

  let { form }: { form: DiscordForm } = $props();
</script>

<div class="body">
  <RulesEditor
    rules={form.settings.rules}
    tags={form.tags}
    collections={form.collections}
    onchange={(rules) => form.set('rules', rules)}
  />
</div>

<style>
  .body {
    padding: var(--space-4);
  }
</style>
