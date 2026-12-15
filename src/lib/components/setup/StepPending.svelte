<script lang="ts">
  let { kind }: { kind: 'achievements' | 'configs' } = $props();

  const TEXT = {
    achievements: {
      title: 'Achievement sources',
      body: 'No achievement source was detected for this game yet. Nothing is needed here; you can add one later from the game.',
    },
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
