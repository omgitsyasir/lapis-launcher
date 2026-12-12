<script lang="ts">
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  const extensions = [
    { name: 'lapis-emu-steam', summary: 'Storefront emulator applied through a filesystem overlay.', enabled: true },
    { name: 'lapis-emu-epic', summary: 'Storefront emulator for a second client.', enabled: false },
    { name: 'lapis-hud', summary: 'In-game overlay that talks to the launcher.', enabled: false },
  ];
</script>

<h1>Extensions</h1>
<ul>
  {#each extensions as extension (extension.name)}
    <Card as="li">
      <h2 class="mono">{extension.name}</h2>
      <p>{extension.summary}</p>
      <Pill tone={extension.enabled ? 'installed' : 'neutral'}>
        {extension.enabled ? 'Enabled' : 'Available'}
      </Pill>
    </Card>
  {/each}
</ul>

<style>
  h1 {
    margin-bottom: 1rem;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(14rem, 100%), 1fr));
    gap: 0.75rem;
  }

  h2 {
    font-family: var(--font-mono);
    font-size: 0.9375rem;
  }

  p {
    margin: 0.375rem 0 0.625rem;
  }
</style>
