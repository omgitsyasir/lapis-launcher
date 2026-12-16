<script lang="ts">
  import { tick } from 'svelte';
  import Settings from 'lucide-svelte/icons/settings';
  import type { GameView } from '../../game';
  import { menuItems, type MenuItemId } from '../../game-menu';
  import { compat } from '../../stores/compat.svelte';
  import { gameEdit } from '../../stores/game-edit.svelte';
  import { libraryEdit } from '../../stores/library-edit.svelte';
  import { library } from '../../stores/library.svelte';
  import { splitAlias } from '../../stores/split-alias.svelte';
  import Button from '../ui/Button.svelte';
  import DifferentGamesAction from './DifferentGamesAction.svelte';
  import UninstallDialog from './UninstallDialog.svelte';

  let { game }: { game: GameView } = $props();

  let root = $state<HTMLElement>();
  let menu = $state<HTMLElement>();
  let dialog = $state<UninstallDialog>();
  let different = $state<DifferentGamesAction>();
  let open = $state(false);

  let running = $derived(game.state === 'Running' || game.state === 'Suspended');
  let busy = $derived(library.pending.get(game.id) !== undefined);
  let items = $derived(
    menuItems({
      canUninstall: game.canUninstall,
      canRescan: game.canRescan,
      canVerify: game.canVerify,
      canSplit: game.aliases.length > 0 && !splitAlias.unavailable,
      running: running || busy,
    }),
  );

  const trigger = () => root?.querySelector<HTMLElement>('button[aria-haspopup]');
  const entries = () => [...(menu?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];

  async function toggle(): Promise<void> {
    open = !open;
    if (open) {
      await tick();
      entries()[0]?.focus();
    }
  }

  function close(refocus = true): void {
    open = false;
    if (refocus) trigger()?.focus();
  }

  function choose(id: MenuItemId, disabled: boolean): void {
    if (disabled) return;
    close();
    if (id === 'edit') gameEdit.open(game.id);
    else if (id === 'refresh') void libraryEdit.startRefresh(game.id, false);
    else if (id === 'rescan') void compat.rescan(game.id);
    else if (id === 'split') different?.show();
    else if (id === 'uninstall') dialog?.show();
  }

  function onkeydown(event: KeyboardEvent): void {
    if (!open) return;
    const all = entries();
    const at = all.indexOf(document.activeElement as HTMLElement);
    let next: number | null = null;
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      close();
      return;
    }
    if (event.key === 'ArrowDown') next = (at + 1) % all.length;
    else if (event.key === 'ArrowUp') next = (at - 1 + all.length) % all.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = all.length - 1;
    else if (event.key === 'Tab') return close(false);
    if (next === null) return;
    event.preventDefault();
    all[next]?.focus();
  }

  function onoutside(event: PointerEvent): void {
    if (open && root && !root.contains(event.target as Node)) close(false);
  }
</script>

<svelte:window onpointerdown={onoutside} />

<!-- svelte-ignore a11y_no_static_element_interactions (the menu keys are handled for its items) -->
<div class="root" bind:this={root} {onkeydown}>
  <Button
    icon={Settings}
    aria-label="Game settings"
    aria-haspopup="menu"
    aria-expanded={open}
    onclick={() => void toggle()}
  />
  {#if open}
    <div class="menu" role="menu" aria-label="Game settings" bind:this={menu}>
      {#each items as item (item.id)}
        <button
          type="button"
          role="menuitem"
          class={['item', item.id === 'uninstall' && 'danger']}
          aria-disabled={item.disabled}
          title={item.reason ?? undefined}
          tabindex="-1"
          onclick={() => choose(item.id, item.disabled)}
        >
          {item.label}
        </button>
      {/each}
    </div>
  {/if}
</div>
<UninstallDialog bind:this={dialog} {game} />
<DifferentGamesAction bind:this={different} {game} />

<style>
  .root {
    position: relative;
  }

  .menu {
    position: absolute;
    top: calc(100% + 0.25rem);
    left: 0;
    z-index: 20;
    display: grid;
    min-width: 12.5rem;
    padding: 0.25rem;
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-base);
    box-shadow: 0 8px 24px var(--shadow-color);
  }

  .item {
    padding: 0.4375rem 0.625rem;
    border-radius: calc(var(--radius-base) * 0.75);
    text-align: left;
  }

  .item:hover,
  .item:focus-visible {
    background: var(--bg-hover);
  }

  .item[aria-disabled='true'] {
    color: var(--text-muted);
    opacity: 0.55;
    cursor: not-allowed;
  }

  .danger:not([aria-disabled='true']) {
    color: var(--status-error);
  }
</style>
