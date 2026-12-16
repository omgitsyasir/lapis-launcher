<script lang="ts">
  let { kind }: { kind: 'configs' } = $props();

  const TEXT = {
    configs: {
      title: 'Config files',
      body: 'No config files were detected for this game yet. Nothing is needed here; you can add some later from the game.',
    },
  };
  let text = $derived(TEXT[kind]);
</script>

<section>
  <h3>{text.title}</h3>
  <p class="muted">{text.body}</p>
</section>

<style>
  h3 {
    margin: 0 0 0.25rem;
  }
</style>
