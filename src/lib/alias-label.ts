// Names a merged record for the "These are different games" dialog. The alias is a game id; the
// store prefix or a device name inside it says where it came from. Never shows the raw id.

import { shortId } from './format.ts';

const STORES: Record<string, string> = {
  steam: 'Steam', epic: 'Epic', gog: 'GOG', itch: 'itch.io', ea: 'EA', ubisoft: 'Ubisoft', xbox: 'Xbox',
};

const slug = (text: string): string => text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

/** "the Steam record", "the record from Steam Deck", or "the other record". */
export function aliasName(id: string, deviceNames: readonly string[] = []): string {
  const store = STORES[id.split(':')[0]?.toLowerCase() ?? ''];
  if (id.includes(':') && store) return `the ${store} record`;
  const lower = slug(id);
  const device = deviceNames.find((name) => slug(name) && lower.includes(slug(name)));
  return device ? `the record from ${device}` : 'the other record';
}

/** One label per id; two that read the same get their short id added so they stay apart. */
export function aliasLabels(ids: readonly string[], deviceNames: readonly string[] = []): Record<string, string> {
  const names = ids.map((id) => aliasName(id, deviceNames));
  const out: Record<string, string> = {};
  ids.forEach((id, index) => {
    const same = names.filter((name) => name === names[index]).length > 1;
    out[id] = same ? `${names[index]} (${shortId(id)})` : (names[index] ?? '');
  });
  return out;
}

export const capitalize = (text: string): string => text.charAt(0).toUpperCase() + text.slice(1);
