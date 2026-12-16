import type { CloudSync } from '../cloud-status';

const MINUTE = 60_000;
const ago = (minutes: number) => new Date(Date.now() - minutes * MINUTE).toISOString();

/**
 * Preview only: sample sync records by place in the library, so every cloud state can be
 * reviewed (a conflict comes from PREVIEW_CONFLICT_INDEXES; the rest are off). Live there are none.
 */
export function previewCloudSync(index: number): CloudSync | null {
  switch (index) {
    case 0:
    case 7:
      return { status: 'synced', at: ago(4) };
    case 1:
      return { status: 'syncing', at: null };
    case 4:
      return { status: 'synced', at: ago(95) };
    default:
      return null;
  }
}

/** Places whose preview shows a save conflict. */
export const PREVIEW_CONFLICT_INDEXES: readonly number[] = [3];
