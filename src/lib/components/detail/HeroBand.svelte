<script lang="ts">
  import type { GameView } from '../../game';
  import { corsMode } from '../../image-url';
  import type { GameDetails, LogoPin } from '../../media-types';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  // Where the logo sits in the band: flex alignment, and the image within its box.
  const PINS: Record<LogoPin, { x: string; y: string; at: string }> = {
    BottomLeft: { x: 'flex-start', y: 'flex-end', at: 'left bottom' },
    BottomCenter: { x: 'center', y: 'flex-end', at: 'center bottom' },
    CenterCenter: { x: 'center', y: 'center', at: 'center' },
    UpperCenter: { x: 'center', y: 'flex-start', at: 'center top' },
    UpperLeft: { x: 'flex-start', y: 'flex-start', at: 'left top' },
  };

  let broken = $state<string[]>([]);
  const usable = (url: string | null | undefined) => (url && !broken.includes(url) ? url : null);
  const fail = (url: string) => (broken = [...broken, url]);
  // A tint that failed with `crossorigin` is tried once without it.
  let retried = $state<string[]>([]);
  function failTint(url: string): void {
    if (corsMode(url) && !retried.includes(url)) retried = [...retried, url];
    else fail(url);
  }

  let hero = $derived(usable(game.background) ?? usable(details?.art.hero));
  let logo = $derived(usable(details?.art.logo) ?? usable(game.logo));
  let position = $derived(details?.art.logoPosition ?? null);
  let pin = $derived(PINS[position?.pinned ?? 'BottomLeft']);
  let tint = $derived(usable(game.cover) ?? usable(game.header));

  // Keyboard users land on the title instead of losing focus with the grid.
  const focusOnMount = (node: HTMLElement) => node.focus({ preventScroll: true });
</script>

<header class={['band', hero && 'art']}>
  {#if hero}
    <img class="hero" src={hero} alt="" onerror={() => fail(hero)} />
  {:else if tint}
    <img
      class="tint"
      src={tint}
      alt=""
      crossorigin={retried.includes(tint) ? undefined : corsMode(tint)}
      onerror={() => failTint(tint)}
    />
  {/if}
  <div class="place" style="justify-content: {pin.x}; align-items: {pin.y}">
    {#if logo}
      <img
        class="logo"
        src={logo}
        alt=""
        style="width: {position?.widthPct ?? 40}%; height: {position?.heightPct ?? 50}%;
          object-position: {pin.at}"
        onerror={() => fail(logo)}
      />
    {/if}
    <h1 class={[logo && 'sr-only']} tabindex="-1" {@attach focusOnMount}>{game.title}</h1>
  </div>
</header>

<style>
  .band {
    position: relative;
    aspect-ratio: 1920 / 620;
    min-height: 14rem;
    width: calc(100% + 2.5rem);
    margin: -1.25rem -1.25rem 0;
    overflow: hidden;
    isolation: isolate;
  }

  .hero,
  .tint {
    position: absolute;
    inset: 0;
    z-index: -2;
    width: 100%;
    max-width: none;
    height: 100%;
    object-fit: cover;
  }

  .tint {
    filter: blur(48px) saturate(1.2);
    transform: scale(1.3);
    opacity: 0.6;
  }

  .band::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(to bottom, var(--scrim), var(--bg-canvas));
  }

  .art::after {
    background: linear-gradient(
      to top,
      var(--hero-shade),
      color-mix(in oklab, var(--hero-shade) 30%, transparent)
    );
  }

  .place {
    position: absolute;
    inset: 1.25rem;
    display: flex;
  }

  .logo {
    max-width: 100%;
    object-fit: contain;
    filter: var(--logo-shadow);
  }

  .art h1 {
    color: var(--hero-text);
  }
</style>
