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

  // The art zooms once after it has loaded.
  let loadedUrl = $state<string | null>(null);
  let loaded = $derived(loadedUrl !== null && loadedUrl === (hero ?? tint));
  const markLoaded = (node: HTMLImageElement) => {
    if (node.complete && node.naturalWidth > 0) loadedUrl = node.getAttribute('src');
  };

  // While the page scrolls, the art drifts a little slower than the page (hero only).
  const DRIFT_RATE = 0.2;
  const DRIFT_MAX = 40;
  function drift(node: HTMLElement): (() => void) | void {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    let scroller = node.parentElement;
    while (scroller && !/(auto|scroll)/.test(getComputedStyle(scroller).overflowY)) {
      scroller = scroller.parentElement;
    }
    const target = scroller;
    if (!target) return;
    let frame = 0;
    const update = () => {
      frame = 0;
      node.style.setProperty('--drift', `${Math.min(DRIFT_MAX, target.scrollTop * DRIFT_RATE)}px`);
    };
    const onscroll = () => {
      if (!frame) frame = requestAnimationFrame(update);
    };
    target.addEventListener('scroll', onscroll, { passive: true });
    return () => {
      target.removeEventListener('scroll', onscroll);
      cancelAnimationFrame(frame);
    };
  }
</script>

<header class={['band', hero && 'art']} {@attach drift}>
  {#if hero}
    <img
      class={['hero', loaded && 'loaded']}
      src={hero}
      alt=""
      onload={(event) => (loadedUrl = event.currentTarget.getAttribute('src'))}
      onerror={() => fail(hero)}
      {@attach markLoaded}
    />
  {:else if tint}
    <img
      class={['tint', loaded && 'loaded']}
      src={tint}
      alt=""
      crossorigin={retried.includes(tint) ? undefined : corsMode(tint)}
      onload={(event) => (loadedUrl = event.currentTarget.getAttribute('src'))}
      onerror={() => failTint(tint)}
      {@attach markLoaded}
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
  {#if game.developer}<p class="developer">{game.developer}</p>{/if}
</header>

<style>
  .band {
    --drift: 0px;
    position: relative;
    height: clamp(260px, 38vh, 420px);
    border-radius: calc(var(--radius-base) * 2);
    overflow: hidden;
    isolation: isolate;
  }

  /* Slack above and below so the drift never shows an edge. */
  .hero,
  .tint {
    position: absolute;
    inset: -40px 0;
    z-index: -2;
    width: 100%;
    max-width: none;
    height: calc(100% + 80px);
    object-fit: cover;
  }

  .hero,
  .tint {
    translate: 0 var(--drift);
  }

  .hero.loaded,
  .tint.loaded {
    animation: zoom var(--motion-ambient) var(--ease-out) forwards;
  }

  @keyframes zoom {
    from {
      scale: 1;
    }
    to {
      scale: 1.03;
    }
  }

  .tint {
    filter: blur(48px) saturate(1.2);
    transform: scale(1.3);
    opacity: 0.6;
  }

  /* The bottom and left edges fade to the canvas. */
  .band::after {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background:
      linear-gradient(to top, var(--bg-canvas), transparent 45%),
      linear-gradient(to right, var(--hero-shade), transparent 55%);
  }

  .place {
    position: absolute;
    inset: var(--space-5) var(--space-5) 3.25rem var(--space-6);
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

  h1 {
    font-size: 2.75rem;
    font-weight: 800;
    letter-spacing: -0.02em;
  }

  .developer {
    position: absolute;
    left: var(--space-6);
    bottom: var(--space-4);
    color: var(--hero-text);
    font-size: var(--text-sm);
    opacity: 0.8;
  }

  @media (prefers-reduced-motion: reduce) {
    .hero,
    .tint,
    .hero.loaded,
    .tint.loaded {
      animation: none;
      translate: none;
    }
  }
</style>
