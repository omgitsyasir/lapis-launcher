<script lang="ts">
  import HardDrive from 'lucide-svelte/icons/hard-drive';
  import Monitor from 'lucide-svelte/icons/monitor';
  import logo from '../../assets/lapis.svg';
  import type { PreviewImage, PreviewModel } from '../../discord-types';
  import Card from '../ui/Card.svelte';

  let { model }: { model: PreviewModel } = $props();

  let broken = $state<string[]>([]);
  const shown = (image: PreviewImage | null) =>
    image?.url && !broken.includes(image.url) ? image.url : null;
  // Clickable parts read as links in the preview.
  const link = (part: PreviewModel['clickable']) => model.clickable === part;
</script>

<Card class="profile" aria-label="Profile card">
  {#if model.hidden}
    <p class="muted hidden">{model.hidden}</p>
    <p class="hint">Nothing shows on your profile.</p>
  {:else}
    <p class="heading">Playing</p>
    <div class="body">
      <div class={['art', link('art') && 'link']}>
        {#if shown(model.largeImage)}
          <img class="large" src={shown(model.largeImage)} alt={model.largeImage.text}
            onerror={() => (broken = [...broken, model.largeImage.url ?? ''])} />
        {:else}
          <img class="large fallback" src={logo} alt="Lapis" />
        {/if}
        {#if model.smallImage}
          {@const small = model.smallImage}
          {#if small.kind === 'lapis'}
            <img class="small" src={logo} alt={small.text} title={small.text} />
          {:else}
            <span class="small badge" role="img" aria-label={small.text} title={small.text}>
              {#if small.kind === 'platform'}<Monitor size="0.75rem" strokeWidth={1.5} aria-hidden="true" />
              {:else}<HardDrive size="0.75rem" strokeWidth={1.5} aria-hidden="true" />{/if}
            </span>
          {/if}
        {/if}
      </div>
      <div class="lines">
        <strong class={['name', link('title') && 'link']}>{model.name}</strong>
        {#if model.line1}<span>{model.line1}</span>{/if}
        {#if model.line2}<span class={['muted', link('line2') && 'link']}>{model.line2}</span>{/if}
        {#if model.party}<span class="muted">{model.party}</span>{/if}
        {#if model.timer}<span class="mono muted">{model.timer}</span>{/if}
      </div>
    </div>
    {#if model.buttons.length > 0}
      <div class="buttons">
        {#each model.buttons as button, index (index)}
          <span class="fake-button">{button.label}</span>
        {/each}
      </div>
      <p class="hint">Only others see buttons.</p>
    {/if}
  {/if}
</Card>

<style>
  :global(.profile) {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .heading {
    font-size: var(--text-sm);
    font-weight: 600;
  }

  .body {
    display: flex;
    gap: var(--space-3);
  }

  .art {
    position: relative;
    flex-shrink: 0;
  }

  .large {
    display: block;
    width: 4.5rem;
    height: 4.5rem;
    object-fit: cover;
    border-radius: calc(var(--radius-base) * 0.75);
    background: var(--bg-active);
  }

  .fallback {
    padding: var(--space-2);
    object-fit: contain;
  }

  .small {
    position: absolute;
    right: calc(var(--space-1) * -1);
    bottom: calc(var(--space-1) * -1);
    width: 1.5rem;
    height: 1.5rem;
    padding: 0.125rem;
    border: 2px solid var(--bg-surface);
    border-radius: 999px;
    background: var(--bg-active);
  }

  .badge {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    color: var(--text-muted);
  }

  .lines {
    display: flex;
    flex-direction: column;
    min-width: 0;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .name {
    font-weight: 600;
  }

  .buttons {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .fake-button {
    padding: var(--space-1) var(--space-2);
    border: 1px solid var(--border-strong);
    border-radius: calc(var(--radius-base) * 0.75);
    font-size: var(--text-sm);
    text-align: center;
  }

  .link {
    text-decoration: underline;
    text-decoration-color: var(--accent);
    text-underline-offset: 0.15em;
  }

  .art.link .large {
    outline: 2px solid var(--accent);
  }

  .hidden {
    font-size: var(--text-sm);
  }
</style>
