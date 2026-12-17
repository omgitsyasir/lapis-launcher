// The one name a paired device is shown under. A certificate carries no name, so the daemon may
// hold none; a row is never blank.

import { cleanText } from './friend-rows.ts';

const ID_CHARS = 7;

/** The cleaned name, else "Unnamed device · " and the first 7 characters of the id. */
export function deviceLabel(name: string | null | undefined, deviceId: string): string {
  return cleanText(name ?? '') || `Unnamed device · ${cleanText(deviceId).slice(0, ID_CHARS)}`;
}
