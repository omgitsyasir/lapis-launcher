<script lang="ts">
  import type { Achievement, AchievementTier, GameDetails } from '../../media-types';
  import type { PillTone } from '../../status';
  import { prefs } from '../../stores/prefs.svelte';
  import Button from '../ui/Button.svelte';
  import EmptyState from '../patterns/EmptyState.svelte';
  import ProgressBar from '../patterns/ProgressBar.svelte';
  import Card from '../ui/Card.svelte';
  import Pill from '../ui/Pill.svelte';

  let { details }: { details: GameDetails } = $props();

  const TIERS: Record<AchievementTier, { label: string; tone: PillTone }> = {
    common: { label: 'Common', tone: 'neutral' },
    uncommon: { label: 'Uncommon', tone: 'installed' },
    rare: { label: 'Rare', tone: 'accent' },
    ultra_rare: { label: 'Ultra rare', tone: 'warn' },
  };
  const FILTERS = ['All', 'Unlocked', 'Locked'] as const;

  let filter = $state<(typeof FILTERS)[number]>('All');
  let byRarity = $state(false);
  let revealed = $state<string[]>([]);

  let known = $derived(details.progress !== 'unknown');
  let unlocked = $derived(details.achievements.filter((item) => item.unlocked).length);
  let shown = $derived.by(() => {
    const items = details.achievements.filter(
      (item) => !known || filter === 'All' || item.unlocked === (filter === 'Unlocked'),
    );
    return byRarity ? items.sort((a, b) => (a.percent ?? 101) - (b.percent ?? 101)) : items;
  });

  const masked = (item: Achievement) =>
    item.hidden &&
    !item.unlocked &&
    !prefs.values.showHiddenAchievements &&
    !revealed.includes(item.id);

  // Unlocked, or not known: the colour icon. Locked: the gray one, or a grayed colour one.
  function iconOf(item: Achievement): { src: string | null; gray: boolean } {
    const locked = known ? !item.unlocked : masked(item);
    if (!locked) return { src: item.icon, gray: false };
    return item.iconGray ? { src: item.iconGray, gray: false } : { src: item.icon, gray: true };
  }
</script>

<Card>
  {#if known}
    <p>
      {unlocked} of {details.achievements.length} unlocked
      {#if details.progress === 'sample'}<Pill tone="warn">Sample progress</Pill>{/if}
    </p>
    <ProgressBar
      value={unlocked / details.achievements.length}
      label="Achievements unlocked"
      fillKey="achievements-tab:{details.canonicalId}"
    />
  {:else}
    <p>{details.achievements.length} achievements</p>
  {/if}
  <div class="controls">
    {#if known}
      {#each FILTERS as option (option)}
        <Button size="sm" aria-pressed={filter === option} onclick={() => (filter = option)}>
          {option}
        </Button>
      {/each}
    {/if}
    <Button size="sm" aria-pressed={byRarity} onclick={() => (byRarity = !byRarity)}>
      Rarest first
    </Button>
  </div>
  <ul>
    {#each shown as item (item.id)}
      {@const icon = iconOf(item)}
      {@const hidden = masked(item)}
      <li class="list-row">
        {#if icon.src}
          <img class={[icon.gray && 'gray']} src={icon.src} alt="" width="48" height="48" loading="lazy" />
        {:else}
          <span class="blank" aria-hidden="true"></span>
        {/if}
        <div class="text">
          <p class="name">{hidden ? 'Hidden achievement' : item.name}</p>
          {#if !hidden}
            <p class="hint">
              {item.description ?? (item.hidden ? 'The store does not publish a description.' : '')}
            </p>
          {/if}
          {#if known}<span class="sr-only">{item.unlocked ? 'Unlocked' : 'Locked'}</span>{/if}
        </div>
        {#if hidden}
          <Button size="sm" onclick={() => (revealed = [...revealed, item.id])}>Reveal</Button>
        {/if}
        {#if item.tier}
          <Pill tone={TIERS[item.tier].tone}>{TIERS[item.tier].label}</Pill>
        {/if}
        {#if item.percent !== null}
          <span class="mono muted percent">{item.percent}%</span>
        {/if}
      </li>
    {:else}
      <EmptyState as="li" text="No achievements in this list." />
    {/each}
  </ul>
</Card>

<style>
  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: var(--space-3) 0;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  img,
  .blank {
    width: 3rem;
    height: 3rem;
    border-radius: calc(var(--radius-base) * 0.75);
  }

  .blank {
    background: var(--bg-active);
  }

  .gray {
    filter: grayscale(1);
  }

  .text {
    flex: 1 1 10rem;
  }

  .name {
    font-weight: 600;
  }

  .percent {
    min-width: 3.5rem;
    text-align: right;
  }
</style>
