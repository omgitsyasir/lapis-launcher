<script lang="ts">
  import Check from 'lucide-svelte/icons/check';
  import ShieldAlert from 'lucide-svelte/icons/shield-alert';
  import TriangleAlert from 'lucide-svelte/icons/triangle-alert';
  import X from 'lucide-svelte/icons/x';
  import { compatVerdict, emuLabel, featureRows, verdictLabel, type Verdict } from '../../compat-logic';
  import type { GameView } from '../../game';
  import type { GameDetails } from '../../media-types';
  import { processorView } from '../../processor-logic';
  import type { PillTone } from '../../status';
  import { compat } from '../../stores/compat.svelte';
  import { emulator } from '../../stores/emulator.svelte';
  import { processor } from '../../stores/processor.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';
  import QuickFacts from './QuickFacts.svelte';

  let { game, details }: { game: GameView; details: GameDetails | null } = $props();

  const TONES: Record<Verdict, PillTone> = {
    good: 'installed', limited: 'warn', blocked: 'error', unknown: 'neutral',
  };

  $effect(() => {
    void compat.load(game.id);
    void emulator.loadInfo(game.id);
  });

  let info = $derived(compat.cache.get(game.id));
  let probe = $derived(info?.probe ?? null);
  let protectedBy = $derived(emulator.info.get(game.id)?.overlayBlocked ?? []);
  let verdict = $derived(compatVerdict(probe, protectedBy));
  let rows = $derived(featureRows(probe));
  let sdk = $derived(!probe ? 'Unknown' : probe.steamworks ? (probe.steamworks.sdkVersion ?? 'Unknown version') : 'Not found');
  let run = $derived(processorView(game.processor, processor.running.has(game.id)));
  let emu = $derived(emuLabel(probe, protectedBy));
</script>

<Card class="compat" aria-label="Game info and compatibility">
  <h2>Game info &amp; compatibility</h2>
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
    <dd>
      <Pill tone={run.tone}>{run.label}</Pill>
      {#if run.message}<span class="hint">{run.message}</span>{/if}
    </dd>
  </dl>
  {#if protectedBy.length}
    <Notice tone="error" boxed role="note">
      <ShieldAlert size="1rem" strokeWidth={1.5} aria-hidden="true" />
      <strong>Protected: {protectedBy.join('; ')}.</strong>
      An emulator is never used for this game.
    </Notice>
  {/if}
  {#if probe?.antiCheat.length}
    <Notice tone="error" boxed role="note">
      <ShieldAlert size="1rem" strokeWidth={1.5} aria-hidden="true" />
      <strong>Anti-cheat: {probe.antiCheat.join(', ')}.</strong>
      Online play may be blocked; Lapis cannot emulate anti-cheat.
    </Notice>
  {/if}
  {#if probe?.launchers.length}
    <Notice tone="warn" boxed role="note">
      <TriangleAlert size="1rem" strokeWidth={1.5} aria-hidden="true" />
      <strong>Third-party launcher: {probe.launchers.join(', ')}.</strong>
      This game starts another launcher, which may need its own sign-in.
    </Notice>
  {/if}
  <hr />
  <QuickFacts {game} {details} />
</Card>

<style>
  h2 {
    margin-bottom: var(--space-2);
  }

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: center;
    gap: var(--space-2) var(--space-4);
  }

  :global(.compat .boxed) {
    margin-top: var(--space-3);
  }

  :global(.compat .boxed svg) {
    margin-right: var(--space-1);
    vertical-align: -0.2em;
  }

  dd .hint {
    display: block;
    margin-top: 0.125rem;
    overflow-wrap: anywhere;
  }

  .ok,
  .no {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }

  .ok {
    color: var(--status-installed);
  }

  .no {
    color: var(--status-error);
  }

  hr {
    margin: var(--space-4) 0;
    border: 0;
    border-top: 1px solid var(--border-subtle);
  }
</style>
