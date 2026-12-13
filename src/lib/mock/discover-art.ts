// Local cover art for the mock search: deterministic, never a remote URL.

import type { CandidateArtwork } from '../search-types';
import celeste from '../assets/covers/celeste.svg';
import terraria from '../assets/covers/terraria.svg';
import { generatedCover } from '../styles/cover-art';


export function hash(text: string): number {
  let value = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) {
    value ^= text.charCodeAt(i);
    value = Math.imul(value, 0x01000193) >>> 0;
  }
  return value;
}

const OWN: Record<string, string> = { 'steam:504230': celeste, 'steam:105600': terraria };

export function artFor(canonicalId: string): CandidateArtwork {
  const url = OWN[canonicalId] ?? generatedCover(hash(canonicalId));
  return { capsuleUrl: url, coverUrl: url, headerUrl: url, heroUrl: url };
}

/** Four distinct generated covers for a tag card. */
export function tagArt(tagId: string): string[] {
  return [0, 1, 2, 3].map((i) => generatedCover(hash(`${tagId}/${i}`) + i * 90));
}
