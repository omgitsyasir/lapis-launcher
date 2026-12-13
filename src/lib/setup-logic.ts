// Whether a game can be played here, and what the main button does about it.
// Pure, so node --test can load it. `deriveSetup` mirrors the engine's `SetupStatus::of`
// for the preview; live, the engine sends `capabilities.setup`.

import type { SetupStatus } from './install-types';
import type { GameState } from './types';

export type PrimaryAction = 'stop' | 'play' | 'setup' | 'resume' | 'notInstalled' | 'unavailable';

interface SetupSource {
  state: GameState;
  installDir: string | null;
  /** The preview's seeded games carry none and count as having them. */
  actions?: unknown[];
}

export function deriveSetup({ state, installDir, actions }: SetupSource): SetupStatus {
  if (installDir === null) return 'notInstalled';
  switch (state) {
    case 'Catalog': case 'Available': case 'Queued': case 'Transferring':
      return 'notInstalled';
    case 'Running': case 'Suspended':
      return 'ready';
    case 'Installed':
      return actions === undefined || actions.length > 0 ? 'ready' : 'needsSetup';
    default:
      return 'needsSetup';
  }
}

interface PrimaryInput {
  setup: SetupStatus;
  canPlay: boolean;
  running: boolean;
  resumable: boolean;
}

export function primaryAction({ setup, canPlay, running, resumable }: PrimaryInput): PrimaryAction {
  if (running) return 'stop';
  if (setup === 'ready') return canPlay ? 'play' : 'unavailable';
  if (setup === 'needsSetup') return 'setup';
  return resumable ? 'resume' : 'notInstalled';
}

export type StoreId = { ok: true; id: string } | { ok: false; message: string };

const ID_HELP = 'Use a Steam app id like 1245620, or namespace:id like steam:1245620.';

export function parseStoreId(input: string): StoreId {
  const text = input.trim();
  if (/^\d+$/.test(text)) return { ok: true, id: `steam:${text}` };
  const found = /^([a-z0-9-]+):(\S+)$/i.exec(text);
  if (!found) return { ok: false, message: text ? `Not a store id. ${ID_HELP}` : ID_HELP };
  return { ok: true, id: `${found[1]!.toLowerCase()}:${found[2]}` };
}

const DRIVE = /^[a-z]:/i;

/** `picked` relative to the install folder when it is inside it, otherwise unchanged. */
export function relativeToInstall(installDir: string | null, picked: string): string {
  if (!installDir) return picked;
  const flat = (path: string) => path.replace(/\\/g, '/');
  const base = flat(installDir).replace(/\/+$/, '');
  const fold = DRIVE.test(base) ? (text: string) => text.toLowerCase() : (text: string) => text;
  const target = flat(picked);
  if (!base || !fold(target).startsWith(`${fold(base)}/`)) return picked;
  const rest = picked.slice(base.length + 1);
  return rest === '' ? picked : rest;
}
