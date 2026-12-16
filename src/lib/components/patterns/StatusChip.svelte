<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import type { IconComponent } from '../../icon';

  type Tone = 'installed' | 'neutral' | 'syncing' | 'warn' | 'emulator' | 'error';

  type Props = {
    tone: Tone;
    icon: IconComponent;
    /** Visible text; with `compact` it becomes the accessible name only. */
    label: string;
    /** Icon-only size for library cards. */
    compact?: boolean;
    /** With a handler the chip is a button (the warn chip, "resolve"). */
    onclick?: HTMLButtonAttributes['onclick'];
  };

  let { tone, icon: Icon, label, compact = false, onclick }: Props = $props();

  // One-off cue when the tone changes (never on first render): pulse into installed, shake into warn.
  const CUE_MS = 900;
  let seen: Tone | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let cue = $state<'pulse' | 'shake' | ''>('');
  $effect(() => {
    const now = tone;
    if (seen !== undefined && seen !== now) {
      cue = now === 'installed' ? 'pulse' : now === 'warn' ? 'shake' : '';
      // animationend never fires when motion is reduced, so clear the cue on a timer too.
      clearTimeout(timer);
      if (cue) timer = setTimeout(() => (cue = ''), CUE_MS);
    }
    seen = now;
    return () => clearTimeout(timer);
  });
</script>

{#snippet inner()}
  <span class={['glyph', tone === 'syncing' && 'spin']}>
    <Icon size={compact ? '0.875rem' : '0.9375rem'} strokeWidth={1.75} aria-hidden="true" />
  </span>
  {#if !compact}{label}{/if}
{/snippet}

{#if onclick}
  <button type="button" class={['chip', tone, compact && 'compact', cue]} onanimationend={() => (cue = '')} aria-label={compact ? label : undefined} {onclick}>
    {@render inner()}
  </button>
{:else}
  <span class={['chip', tone, compact && 'compact', cue]} onanimationend={() => (cue = '')} role={compact ? 'img' : undefined} aria-label={compact ? label : undefined} title={compact ? label : undefined}>
    {@render inner()}
  </span>
{/if}

<style>
  .chip {
    --tone: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    height: 1.75rem;
    padding: 0 0.6875rem;
    border: 1px solid color-mix(in oklab, var(--tone) 38%, transparent);
    position: relative;
    border-radius: 999px;
    background: color-mix(in oklab, var(--tone) 12%, transparent);
    color: var(--tone);
    font-size: var(--text-xs);
    font-weight: 550;
    white-space: nowrap;
  }

  .compact {
    justify-content: center;
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
  }

  button.chip {
    cursor: pointer;
  }

  button.chip:hover {
    background: color-mix(in oklab, var(--tone) 22%, transparent);
  }

  .installed {
    --tone: var(--status-installed);
  }

  .neutral {
    --tone: var(--text-secondary);
    background: var(--bg-surface);
    border-color: var(--border-subtle);
  }

  .syncing {
    --tone: var(--status-running);
  }

  .warn {
    --tone: var(--status-warn);
  }

  .emulator {
    --tone: var(--tone-violet);
  }

  .error {
    --tone: var(--status-error);
  }

  .glyph {
    display: inline-flex;
  }

  .spin {
    animation: spin var(--motion-spin) linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* Pulse: a ring that grows and fades once (transform and opacity only). */
  .pulse::after {
    content: '';
    position: absolute;
    inset: -1px;
    border: 1px solid var(--tone);
    border-radius: inherit;
    pointer-events: none;
    opacity: 0;
    animation: ring var(--motion-slow) var(--ease-out);
  }

  .shake {
    animation: shake var(--motion-slow) var(--ease-standard);
  }

  @keyframes ring {
    from {
      opacity: 0.8;
      transform: scale(1);
    }
    to {
      opacity: 0;
      transform: scale(1.35);
    }
  }

  @keyframes shake {
    20% {
      transform: translateX(-3px);
    }
    45% {
      transform: translateX(3px);
    }
    70% {
      transform: translateX(-2px);
    }
    to {
      transform: translateX(0);
    }
  }
</style>
