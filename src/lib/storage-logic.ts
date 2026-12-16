// Pure helpers for the Data & storage page: totals, shares and bar segments.

import { formatBytes } from './format.ts';
import type { StorageCategory, StorageUsage } from './storage-types';

/** The order the page lists categories in. */
export const STORAGE_ORDER: StorageCategory[] = ['games', 'snapshots', 'transfers', 'extensions', 'media', 'library'];

/** A category's segment is never thinner than this share of the bar. */
export const MIN_SEGMENT = 1.5;

export interface BarSegment {
  category: StorageCategory;
  /** Percent of the bar; segments sum to 100 (or are all 0 when nothing is used). */
  percent: number;
}

export function totalBytes(usage: StorageUsage): number {
  return STORAGE_ORDER.reduce((sum, key) => sum + usage.categories[key].bytes, 0);
}

/** Each category's real share of the total, in percent (0 for all when the total is 0). */
export function shares(usage: StorageUsage): Record<StorageCategory, number> {
  const total = totalBytes(usage);
  return Object.fromEntries(
    STORAGE_ORDER.map((key) => [key, total === 0 ? 0 : (usage.categories[key].bytes / total) * 100]),
  ) as Record<StorageCategory, number>;
}

/** Bar segments for the non-empty categories: tiny ones get `MIN_SEGMENT`, the rest give up the difference. */
export function barSegments(usage: StorageUsage): BarSegment[] {
  const share = shares(usage);
  const present = STORAGE_ORDER.filter((key) => usage.categories[key].bytes > 0);
  if (present.length === 0) return [];
  const tiny = present.filter((key) => share[key] < MIN_SEGMENT);
  const spare = 100 - tiny.length * MIN_SEGMENT;
  const bigTotal = present.filter((key) => !tiny.includes(key)).reduce((sum, key) => sum + share[key], 0);
  return present.map((category) => ({
    category,
    percent: tiny.includes(category) ? MIN_SEGMENT : bigTotal === 0 ? 0 : (share[category] / bigTotal) * spare,
  }));
}

/** "477.0 GB", or "0 KB" for nothing. */
export const formatSize = (bytes: number): string => (bytes <= 0 ? '0 KB' : formatBytes(bytes));

/** A whole-percent label that is never "0%" for something that exists. */
export const formatShare = (percent: number): string =>
  percent <= 0 ? '0%' : percent < 1 ? '<1%' : `${Math.round(percent)}%`;

/** Whole percents per category that sum to 100 (largest remainder); all 0 when nothing is used. */
export function wholePercents(usage: StorageUsage): Record<StorageCategory, number> {
  const share = shares(usage);
  const floors = STORAGE_ORDER.map((key) => Math.floor(share[key]));
  let left = totalBytes(usage) === 0 ? 0 : 100 - floors.reduce((a, b) => a + b, 0);
  const byRemainder = STORAGE_ORDER.map((key, i) => ({ i, rest: share[key] - floors[i]! }))
    .sort((a, b) => b.rest - a.rest || a.i - b.i);
  for (const { i } of byRemainder) {
    if (left <= 0) break;
    floors[i]! += 1;
    left -= 1;
  }
  return Object.fromEntries(STORAGE_ORDER.map((key, i) => [key, floors[i]])) as Record<StorageCategory, number>;
}
