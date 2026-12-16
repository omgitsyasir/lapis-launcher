<script lang="ts">
  import type { KindOption } from '../../../remote-form-logic';
  import type { Provider } from '../../../sync-logic';
  import { KIND_HINTS, PROVIDER_ICONS } from './provider-icons';

  type Props = { kinds: KindOption[]; onpick: (id: string) => void };

  let { kinds, onpick }: Props = $props();
</script>

<ul class="kinds">
  {#each kinds as kind (kind.id)}
    {@const look = PROVIDER_ICONS[(kind.id in PROVIDER_ICONS ? kind.id : 'other') as Provider]}
    {@const Icon = look.icon}
    <li>
      <button type="button" class="kind" style:--tone={`var(--tone-${look.tone})`} onclick={() => onpick(kind.id)}>
        <span class="square" aria-hidden="true"><Icon size="1.125rem" strokeWidth={1.75} /></span>
        <span class="text">
          <b>{kind.name}</b>
          {#if KIND_HINTS[kind.id]}<span class="hint">{KIND_HINTS[kind.id]}</span>{/if}
        </span>
      </button>
    </li>
  {/each}
</ul>

<style>
  .kinds {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
    gap: var(--space-2);
  }

  .kind {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    padding: var(--space-3);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    background: var(--bg-surface);
    text-align: left;
  }

  .kind:hover {
    background: var(--bg-hover);
    border-color: var(--border-strong);
  }

  .square {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 2.125rem;
    height: 2.125rem;
    border-radius: calc(var(--radius-base) * 1.1);
    background: color-mix(in oklab, var(--tone) 16%, transparent);
    color: var(--tone);
  }

  .text {
    display: grid;
    gap: var(--space-1);
    min-width: 0;
  }
</style>
