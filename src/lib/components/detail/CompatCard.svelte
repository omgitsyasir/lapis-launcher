<script lang="ts">
  import Check from 'lucide-svelte/icons/check';
  import ChevronRight from 'lucide-svelte/icons/chevron-right';
  import ShieldAlert from 'lucide-svelte/icons/shield-alert';
  import ShieldCheck from 'lucide-svelte/icons/shield-check';
  import TriangleAlert from 'lucide-svelte/icons/triangle-alert';
  import X from 'lucide-svelte/icons/x';
  import { compatVerdict, emuLabel, featureRows, verdictLabel, type Verdict } from '../../compat-logic';
  import type { GameView } from '../../game';
  import { processorView } from '../../processor-logic';
  import type { PillTone } from '../../status';
  import { compat } from '../../stores/compat.svelte';
  import { emulator } from '../../stores/emulator.svelte';
  import { processor } from '../../stores/processor.svelte';
  import Notice from '../patterns/Notice.svelte';
  import Pill from '../ui/Pill.svelte';

  // One row with the verdict; everything else about compatibility sits behind "Details".
  let { game }: { game: GameView } = $props();

  const TONES: Record<Verdict, PillTone> = {
    good: 'installed', limited: 'warn', blocked: 'error', unknown: 'neutral',
  };

  $effect(() => {
    void compat.load(game.id);
    void emulator.loadInfo(game.id);
  });

  let probe = $derived(compat.cache.get(game.id)?.probe ?? null);
  let protectedBy = $derived(emulator.info.get(game.id)?.overlayBlocked ?? []);
  let verdict = $derived(compatVerdict(probe, protectedBy));
  let rows = $derived(featureRows(probe).filter((row) => row.ok !== null));
  let sdk = $derived(!probe ? 'Unknown' : probe.steamworks ? (probe.steamworks.sdkVersion ?? 'Unknown version') : 'Not found');
  let run = $derived(processorView(game.processor, processor.running.has(game.id)));
  let emu = $derived(emuLabel(probe, protectedBy));
</script>

<section class="compat" aria-label="Compatibility">
  <div class="row">
    <ShieldCheck size="1rem" strokeWidth={1.5} aria-hidden="true" />
    <span class="name">Lapis compatibility</span>
    <Pill tone={TONES[verdict]}>{verdictLabel(verdict)}</Pill>
  </div>
  <details>
    <summary>
      <ChevronRight size="0.875rem" strokeWidth={1.75} aria-hidden="true" />
      Details
    </summary>
    <dl>
      <dt class="muted">Launches via lapis-emu</dt>
      <dd>{emu}</dd>
      <dt class="muted">Steamworks SDK</dt>
      <dd class={[probe?.steamworks?.sdkVersion && 'mono']}>{sdk}</dd>
      {#each rows as row (row.label)}
        <dt class="muted">{row.label}</dt>
        <dd>
          {#if row.ok}
            <span class="ok"><Check size="1rem" strokeWidth={1.5} aria-hidden="true" /> Supported</span>
          {:else}
            <span class="no"><X size="1rem" strokeWidth={1.5} aria-hidden="true" /> Not supported</span>
          {/if}
        </dd>
      {/each}
      <dt class="muted">Processor</dt>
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
  </details>
</section>

<style>
  .compat {
    padding: var(--space-3) 0;
    border-block: 1px solid var(--border-subtle);
    font-size: var(--text-sm);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-secondary);
  }

  .name {
    flex: 1;
  }

  summary {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin-top: var(--space-2);
    color: var(--text-muted);
    cursor: pointer;
    list-style: none;
  }

  summary::-webkit-details-marker {
    display: none;
  }

  summary :global(svg) {
    transition: transform var(--motion-fast) var(--ease-standard);
  }

  details[open] summary :global(svg) {
    transform: rotate(90deg);
  }

  dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--space-2) var(--space-4);
    margin-top: var(--space-3);
  }

  .compat :global(.boxed) {
    margin-top: var(--space-3);
  }

  .compat :global(.boxed svg) {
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
</style>
