// What the game settings menu offers, and which entries are switched off.

export type MenuItemId = 'edit' | 'refresh' | 'rescan' | 'verify' | 'split' | 'uninstall';

export interface MenuItem {
  id: MenuItemId;
  label: string;
  disabled: boolean;
  reason: string | null;
}

interface MenuGame {
  canUninstall: boolean;
  canRescan?: boolean;
  canVerify?: boolean;
  /** Sync merged another record into this game, and the core can split it again. */
  canSplit?: boolean;
  running: boolean;
}

const NEEDS_PROVIDER = 'Available when a provider supports it';
const NEEDS_FOLDER = 'Needs an installed game folder';

export function menuItems(game: MenuGame): MenuItem[] {
  const items: MenuItem[] = [
    { id: 'edit', label: 'Edit', disabled: false, reason: null },
    { id: 'refresh', label: 'Refresh metadata', disabled: false, reason: null },
    {
      id: 'rescan', label: 'Re-scan game files',
      disabled: game.canRescan !== true, reason: game.canRescan === true ? null : NEEDS_FOLDER,
    },
    {
      id: 'verify', label: 'Verify files',
      disabled: game.canVerify !== true, reason: game.canVerify === true ? null : NEEDS_PROVIDER,
    },
  ];
  if (game.canSplit === true) {
    items.push({
      id: 'split', label: 'These are different games',
      disabled: game.running, reason: game.running ? 'Close the game first' : null,
    });
  }
  if (game.canUninstall) {
    items.push({
      id: 'uninstall', label: 'Uninstall…',
      disabled: game.running, reason: game.running ? 'Close the game first' : null,
    });
  }
  return items;
}
