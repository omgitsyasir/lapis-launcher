// Merges the store's DLC list with what the engine tracks. Pure: no Svelte or Tauri.

import { loadable } from './image-url.ts';
import type { Dlc } from './media-types';
import type { DlcEntry } from './version-types';

export interface DlcStatus {
  /** What `setDlcActive` takes; `null` when the engine entry has no canonical id. */
  dlcId: string | null;
  installed: boolean;
  active: boolean;
  override: boolean | null;
}

export interface DlcView {
  key: string;
  name: string;
  description: string | null;
  releaseDate: string | null;
  header: string | null;
  status: DlcStatus | null;
}

const statusOf = (entry: DlcEntry): DlcStatus => ({
  dlcId: entry.canonicalId, installed: entry.installed, active: entry.active, override: entry.activeOverride,
});

const norm = (name: string) => name.trim().toLowerCase();

export function mergeDlc(provider: Dlc[], engine: DlcEntry[]): DlcView[] {
  const used = new Set<number>();
  const views: DlcView[] = provider.map((item) => {
    let at = engine.findIndex((entry, i) => !used.has(i) && entry.canonicalId === `steam:${item.appId}`);
    if (at < 0) at = engine.findIndex((entry, i) => !used.has(i) && norm(entry.name) === norm(item.name));
    if (at >= 0) used.add(at);
    const entry = at >= 0 ? engine[at]! : null;
    return {
      key: `p:${item.appId}`,
      name: item.name,
      description: item.description,
      releaseDate: item.releaseDate,
      header: item.header,
      status: entry ? statusOf(entry) : null,
    };
  });
  engine.forEach((entry, index) => {
    if (used.has(index)) return;
    const url = entry.header?.remoteUrl ?? null;
    views.push({
      key: `e:${entry.canonicalId ?? index}`,
      name: entry.name,
      description: entry.description,
      releaseDate: entry.releasedOn ? entry.releasedOn.slice(0, 10) : null,
      header: loadable(url) ? url : null,
      status: statusOf(entry),
    });
  });
  return views;
}

export type ActiveChoice = 'auto' | 'on' | 'off';

export const activeChoice = (override: boolean | null): ActiveChoice =>
  override === null ? 'auto' : override ? 'on' : 'off';

export const choiceValue = (choice: ActiveChoice): boolean | null =>
  choice === 'auto' ? null : choice === 'on';

export const showDlcTab = (providerCount: number, engineCount: number): boolean =>
  providerCount > 0 || engineCount > 0;
