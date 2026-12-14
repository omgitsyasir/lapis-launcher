<script lang="ts">
  import Check from 'lucide-svelte/icons/check';
  import ShieldAlert from 'lucide-svelte/icons/shield-alert';
  import TriangleAlert from 'lucide-svelte/icons/triangle-alert';
  import X from 'lucide-svelte/icons/x';
  import { compatVerdict, featureRows, processorLabel, verdictLabel, type Verdict } from '../../compat-logic';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import type { PillTone } from '../../status';
  import { compat } from '../../stores/compat.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import QuickFacts from './QuickFacts.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  const TONES: Record<Verdict, PillTone> = {
    good: 'installed', limited: 'warn', blocked: 'error', unknown: 'neutral',
  };

  $effect(() => {
    void compat.load(game.id);
  });

  let info = $derived(compat.cache.get(game.id));
  let probe = $derived(info?.probe ?? null);
  let verdict = $derived(compatVerdict(probe));
  let rows = $derived(featureRows(probe));
  let sdk = $derived(!probe ? 'Unknown' : probe.steamworks ? (probe.steamworks.sdkVersion ?? 'Unknown version') : 'Not found');
  let emu = $derived(!probe ? 'Unknown' : probe.willUseEmu ? 'Yes' : 'No');
</script>

<Card class="compat" aria-label="Game info and compatibility">
  <h2>Game Info &amp; Compatibility</h2>
  <dl>
    <dt class="muted">Lapis compatibility</dt>
    <dd><Pill tone={TONES[verdict]}>{verdictLabel(verdict)}</Pill></dd>
    <dt class="muted">Launches via lapis-emu</dt>
    <dd>{emu}</dd>
    <dt class="muted">Steamworks SDK</dt>
    <dd class={[probe?.steamworks?.sdkVersion && 'mono']}>{sdk}</dd>
    {#each rows as row (row.label)}
      <dt class="muted">{row.label}</dt>
      <dd>
        {#if row.ok === null}
          <span class="muted" aria-label="Unknown">—</span>
        {:else if row.ok}
          <span class="ok"><Check size="1rem" strokeWidth={1.5} aria-hidden="true" /> Supported</span>
        {:else}
          <span class="no"><X size="1rem" strokeWidth={1.5} aria-hidden="true" /> Not supported</span>
        {/if}
      </dd>
    {/each}
    <dt class="muted">Executable Processor</dt>
    <dd>{processorLabel(info?.processor ?? null)}</dd>
  </dl>
  {#if probe?.antiCheat.length}
    <div class="warning error" role="note">
      <ShieldAlert size="1rem" strokeWidth={1.5} aria-hidden="true" />
      <p>
        <strong>Anti-cheat: {probe.antiCheat.join(', ')}.</strong>
        Online play may be blocked; Lapis cannot emulate anti-cheat.
      </p>
    </div>
  {/if}
  {#if probe?.launchers.length}
    <div class="warning warn" role="note">
      <TriangleAlert size="1rem" strokeWidth={1.5} aria-hidden="true" />
      <p>
        <strong>Third-party launcher: {probe.launchers.join(', ')}.</strong>
        This game starts another launcher, which may need its own sign-in.
      </p>
    </div>
  {/if}
  <hr />
  <QuickFacts {game} {details} />
</Card>

<style>
  h2 {
    margin-bottom: 0.5rem;
  }

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: 0.375rem 1rem;
  }

  .ok,
  .no {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
  }

  .ok {
    color: var(--status-installed);
  }

  .no {
    color: var(--status-error);
  }

  .warning {
    --tone: var(--status-error);
    display: flex;
    gap: 0.5rem;
    margin-top: 0.75rem;
    padding: 0.5rem 0.625rem;
    border: 1px solid color-mix(in oklab, var(--tone) 45%, transparent);
    border-radius: calc(var(--radius-base) * 0.75);
    background: color-mix(in oklab, var(--tone) 12%, var(--bg-surface));
    font-size: 0.8125rem;
  }

  .warning :global(svg) {
    flex-shrink: 0;
    margin-top: 0.125rem;
    color: var(--tone);
  }

  .warn {
    --tone: var(--status-warn);
  }

  hr {
    margin: 0.875rem 0;
    border: 0;
    border-top: 1px solid var(--border-subtle);
  }
</style>
