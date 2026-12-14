<script lang="ts">
  import { api, isPreviewData, toEngineError } from '../../api';
  import { effectiveOf } from '../../effective';
  import type { EditDraft } from '../../edit-logic';
  import { loadable, userLoadable } from '../../image-url';
  import { toasts } from '../../stores/toasts.svelte';
  import type { EngineError, GameEntity } from '../../types';
  import type { MediaSlot } from '../../user-types';
  import Button from '../ui/Button.svelte';
  import MediaSlotCard from './MediaSlotCard.svelte';
  import ScreenshotList from './ScreenshotList.svelte';
  import TrailerList from './TrailerList.svelte';

  type Props = { draft: EditDraft; game: GameEntity };

  let { draft = $bindable(), game }: Props = $props();

  const SLOTS: { slot: MediaSlot; title: string }[] = [
    { slot: 'icon', title: 'Icon' },
    { slot: 'logo', title: 'Logo' },
    { slot: 'cover', title: 'Cover Image' },
    { slot: 'background', title: 'Background Image' },
  ];

  let error = $state<EngineError | null>(null);
  // What the entity shows now, and what the provider alone would show.
  let current = $derived(game.effective ?? effectiveOf(game));
  let provider = $derived(effectiveOf({ ...game, user: undefined }));
  // A URL the player set may be https; provider artwork must load as it is.
  const url = (image: { remoteUrl: string | null } | null, set: boolean): string | null => {
    const found = image?.remoteUrl ?? null;
    return (set ? userLoadable(found) : loadable(found)) ? found : null;
  };

  async function openFolder(): Promise<void> {
    error = null;
    try {
      await api.openMediaFolder(game.id);
      if (isPreviewData) toasts.push('Preview: the metadata folder would open here.');
    } catch (caught) {
      error = toEngineError(caught);
    }
  }
</script>

<div class="grid">
  {#each SLOTS as { slot, title } (slot)}
    <div class={slot}>
      <MediaSlotCard
        {title}
        bind:media={draft.media[slot]}
        current={url(current[slot], game.user?.[slot]?.kind === 'remote')}
        provider={url(provider[slot], false)}
      />
    </div>
  {/each}
</div>
<ScreenshotList bind:shots={draft.lists.screenshots} effective={current} />
<TrailerList bind:trailers={draft.lists.trailers} effective={current} />
<div class="folder">
  <Button onclick={() => void openFolder()}>Open metadata folder</Button>
  {#if error}
    <p class="error" role="alert">{error.message} ({error.code})</p>
  {/if}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-template-areas: 'icon logo' 'cover background';
    align-items: start;
    gap: 0.75rem;
  }

  .icon { grid-area: icon; }
  .logo { grid-area: logo; }
  .cover { grid-area: cover; }
  .background { grid-area: background; }

  .folder {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-top: 0.75rem;
  }

  .error {
    color: var(--status-error);
    overflow-wrap: anywhere;
  }

  @media (max-width: 52rem) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
      grid-template-areas: 'icon' 'logo' 'cover' 'background';
    }
  }
</style>
