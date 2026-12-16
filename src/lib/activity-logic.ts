// Pure rules behind "Recent activity": items built only from data the launcher already has.
// There are no unlock times in the data, so achievement unlocks are not listed; a kind with
// no data is simply absent.

import { relativeTime, type CloudState } from './cloud-status.ts';
import { formatDate } from './format.ts';
import type { SaveLineageEntry } from './save-types.ts';

export type ActivityKind = 'snapshot' | 'sync' | 'played';

export interface ActivityItem {
  key: string;
  kind: ActivityKind;
  text: string;
  /** ISO time the item happened. */
  at: string;
  /** "4 min ago", or a date once it is more than a month old. */
  when: string;
  device: string | null;
}

export const ACTIVITY_LIMIT = 6;
const MONTH = 30 * 86_400_000;

/** "4 min ago" for recent times, a plain date for older ones. */
export function whenText(iso: string, now: number): string {
  return now - Date.parse(iso) > MONTH ? formatDate(iso) : relativeTime(iso, now);
}

export interface ActivityInput {
  /** The game's save history. */
  saves: readonly SaveLineageEntry[];
  cloud: CloudState;
  lastPlayed: string | null;
  now: number;
  /** A device's name from its id, when it is known. */
  deviceName?: (id: string) => string | null;
  limit?: number;
}

const valid = (iso: string | null | undefined): iso is string => !!iso && !Number.isNaN(Date.parse(iso));

function snapshotText(entry: SaveLineageEntry): string {
  if (entry.label) return `Saved "${entry.label}"`;
  return entry.conflict ? 'Kept your earlier saves before a restore' : 'Took a save snapshot';
}

/** Newest first, at most `limit` items. */
export function recentActivity(input: ActivityInput): ActivityItem[] {
  const { saves, cloud, lastPlayed, now, deviceName, limit = ACTIVITY_LIMIT } = input;
  const items: Omit<ActivityItem, 'when'>[] = [];
  saves.forEach((entry, index) => {
    if (!valid(entry.recordedAt)) return;
    items.push({
      key: `snapshot:${entry.saveId}:${entry.recordedAt}:${index}`,
      kind: 'snapshot',
      text: snapshotText(entry),
      at: entry.recordedAt,
      device: (entry.deviceId && deviceName?.(entry.deviceId)) || null,
    });
  });
  if (cloud.kind === 'synced' && valid(cloud.at)) {
    items.push({ key: 'sync', kind: 'sync', text: 'Saves synced to the cloud', at: cloud.at, device: null });
  }
  if (valid(lastPlayed)) {
    items.push({ key: 'played', kind: 'played', text: 'Played the game', at: lastPlayed, device: null });
  }
  return items
    .sort((a, b) => Date.parse(b.at) - Date.parse(a.at))
    .slice(0, limit)
    .map((item) => ({ ...item, when: whenText(item.at, now) }));
}
