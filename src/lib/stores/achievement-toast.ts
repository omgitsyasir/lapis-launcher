import { details } from './details.svelte';
import { activity } from './activity.svelte';
import { library } from './library.svelte';
import { toasts } from './toasts.svelte';

/** The name the store gives an achievement, read once for a game nobody has opened. */
async function nameOf(canonicalId: string | undefined, apiName: string): Promise<string> {
  if (!canonicalId) return apiName;
  if (details.cache.has(canonicalId)) details.invalidate(canonicalId);
  else await details.load(canonicalId);
  const found = details.cache.get(canonicalId)?.achievements.find((item) => item.id === apiName);
  return found?.name ?? apiName;
}

/** A toast and an activity line; the Achievements tab is read again on the way. */
export async function achievementUnlocked(gameId: string, apiName: string): Promise<void> {
  const title = library.title(gameId);
  const name = await nameOf(library.find(gameId)?.canonicalId, apiName);
  toasts.push(`${title}: ${name}`);
  activity.add('info', 'library', `${title}: achievement unlocked (${name})`);
}
