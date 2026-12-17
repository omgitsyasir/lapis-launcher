<script lang="ts">
  import { friendAvatars } from '../../stores/friend-avatars.svelte';

  type Props = {
    hash: string | null;
    name: string;
    /** Already checked by friend-rows.ts: a known swatch colour, or null. */
    accent: string | null;
    size?: 'sm' | 'lg';
  };

  let { hash, name, accent, size = 'sm' }: Props = $props();
  const url = $derived(friendAvatars.url(hash));
  const letter = $derived([...name.trim()][0]?.toUpperCase() ?? '?');
</script>

<span class={['avatar', size]} style:--ring={accent}>
  {#if url}
    <img src={url} alt="" />
  {:else}
    <span class="letter" aria-hidden="true">{letter}</span>
  {/if}
</span>

<style>
  .avatar {
    display: inline-grid;
    flex-shrink: 0;
    place-items: center;
    width: var(--px);
    height: var(--px);
    overflow: hidden;
    border: 2px solid var(--ring, var(--border-strong));
    border-radius: 50%;
    background: var(--bg-elevated);
  }

  .sm {
    --px: 2.5rem;
  }

  .lg {
    --px: 5rem;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .letter {
    color: var(--text-secondary);
    font-size: calc(var(--px) * 0.4);
    font-weight: 600;
  }
</style>
