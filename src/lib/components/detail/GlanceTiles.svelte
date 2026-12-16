<script lang="ts">
  import BadgeCheck from 'lucide-svelte/icons/badge-check';
  import CircleAlert from 'lucide-svelte/icons/circle-alert';
  import Cloud from 'lucide-svelte/icons/cloud';
  import Gamepad2 from 'lucide-svelte/icons/gamepad-2';
  import MessageSquare from 'lucide-svelte/icons/message-square';
  import Trophy from 'lucide-svelte/icons/trophy';
  import Users from 'lucide-svelte/icons/users';
  import type { GlanceTile, TileKey } from '../../glance-logic';
  import type { IconComponent } from '../../icon';
  import IconTile from '../patterns/IconTile.svelte';

  type Props = { tiles: GlanceTile[]; gameId: string };

  let { tiles, gameId }: Props = $props();

  const ICONS: Record<TileKey, IconComponent> = {
    achievements: Trophy,
    cloud: Cloud,
    controller: Gamepad2,
    deck: BadgeCheck,
    multiplayer: Users,
    presence: MessageSquare,
  };
</script>

{#if tiles.length}
  <div class="tiles">
    {#each tiles as tile (tile.key)}
      <IconTile
        icon={tile.alert ? CircleAlert : ICONS[tile.key]}
        tone={tile.tone}
        value={tile.value}
        label={tile.label}
        progress={tile.progress}
        fillKey={tile.progress === undefined ? undefined : `glance-${tile.key}:${gameId}`}
      />
    {/each}
  </div>
{/if}

<style>
  .tiles {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
  }
</style>
