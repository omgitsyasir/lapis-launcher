import type { SetupStatus } from './install-types';
import type { GameState, LaunchNotice, TransferJob, TransferState } from './types';

export type PillTone = 'neutral' | 'accent' | 'installed' | 'running' | 'warn' | 'error';

export const GAME_STATUS: Record<GameState, { label: string; tone: PillTone }> = {
  Catalog: { label: 'Not installed', tone: 'neutral' },
  Available: { label: 'Available', tone: 'neutral' },
  Queued: { label: 'Queued', tone: 'warn' },
  Transferring: { label: 'Transferring', tone: 'accent' },
  Staged: { label: 'Needs setup', tone: 'warn' },
  Installed: { label: 'Installed', tone: 'installed' },
  Running: { label: 'Running', tone: 'running' },
  Suspended: { label: 'Suspended', tone: 'warn' },
  Broken: { label: 'Broken', tone: 'error' },
};

/** The pill for a game: an installed game with nothing to launch still needs setup. */
export function statusOf(game: { state: GameState; setup: SetupStatus }): { label: string; tone: PillTone } {
  if (game.state === 'Installed' && game.setup === 'needsSetup') {
    return { label: 'Needs setup', tone: 'warn' };
  }
  return GAME_STATUS[game.state];
}

export const TRANSFER_STATUS: Record<TransferState, { label: string; tone: PillTone }> = {
  Queued: { label: 'Queued', tone: 'warn' },
  Running: { label: 'Downloading', tone: 'accent' },
  Paused: { label: 'Paused', tone: 'warn' },
  Completed: { label: 'Done', tone: 'installed' },
  Failed: { label: 'Failed', tone: 'error' },
  Cancelled: { label: 'Cancelled', tone: 'neutral' },
  Interrupted: { label: 'Interrupted', tone: 'warn' },
};

/** Which controls the engine accepts for a job as it is now. */
export function transferActions({ state, error, pendingCommit }: TransferJob) {
  return {
    pause: state === 'Queued' || state === 'Running',
    resume:
      state === 'Paused' || state === 'Interrupted' || state === 'Cancelled' ||
      (state === 'Failed' && (error?.retryable ?? true)),
    // Once the new files are being swapped in, it can only go forward.
    cancel: pendingCommit === null && state !== 'Completed' && state !== 'Cancelled',
    discard: state !== 'Queued' && state !== 'Running',
  };
}

type Plain = Exclude<
  LaunchNotice['type'],
  'conflictCopy' | 'scriptFailed' | 'skippedConfigSession' | 'processorSkipped'
>;

const NOTICES: Record<Plain, string> = {
  changedOutside: 'The saves changed while Lapis was not watching.',
  skippedLinks: 'Links among the saves are not included in the snapshot.',
  skippedSaveRules: 'Some save paths cannot be used on this device.',
  overlayRemoved: 'The game is protected, so its overlay was removed.',
  prefixNotInitialised: 'The first run creates the prefix; saves wait until then.',
  sessionNotRecorded: 'This session could not be recorded, so playtime may be lost.',
  scriptsSkipped: 'Scripts are turned off, so this game\'s scripts were skipped.',
};

export function noticeText(notice: LaunchNotice): string {
  switch (notice.type) {
    case 'conflictCopy':
      return `Changes from an interrupted restore were kept as ${notice.saveId.slice(0, 8)}.`;
    case 'scriptFailed':
      return `A ${notice.hook} script failed: ${notice.reason}`;
    case 'processorSkipped':
      return `The game ran with its original executable: ${notice.reason}`;
    case 'skippedConfigSession':
      return `Another game's config session is unreadable: ${notice.reason}`;
    default:
      return (
        NOTICES[notice.type as Plain] ??
        `Lapis reported a notice it does not recognise (${String(notice.type)}).`
      );
  }
}
