// The stats comparison of a friend's profile: games both of you own, my side against theirs.
// Pure: the caller passes the two documents and the library's canonical ids.

import { cleanText } from './friend-rows.ts';
import { formatPlaytime } from './format.ts';
import type { StatsDoc, StatsGame } from './profile-types';

export const MAX_COMPARE_ROWS = 100;

export interface Side {
  seconds: number;
  unlocked: number | null;
  total: number | null;
  percent: number | null;
}

export interface RareRow {
  id: string;
  name: string;
  percent: number;
  /** Whether I have it; null when my document has no rare list for the game. */
  mineHas: boolean | null;
}

export interface CompareRow {
  canonicalId: string;
  name: string;
  mine: Side;
  theirs: Side;
  rare: RareRow[];
  lead: 'me' | 'them' | 'tie';
}

export type CompareState = 'ready' | 'theyShareNoStats' | 'noSharedGames';

const sideOf = (game: StatsGame | undefined): Side => {
  const total = game?.achievements?.total ?? null;
  const unlocked = game?.achievements?.unlocked ?? null;
  return {
    seconds: game?.seconds ?? 0,
    unlocked: total && total > 0 ? unlocked : null,
    total: total && total > 0 ? total : null,
    percent: total && total > 0 && unlocked !== null ? Math.round((unlocked / total) * 100) : null,
  };
};

export function compareStats(
  mine: StatsDoc | undefined,
  theirs: StatsDoc | undefined,
  owned: ReadonlySet<string>,
  /** Library titles by canonical id: the display name when the library has the game. */
  titles: ReadonlyMap<string, string> = new Map(),
): { state: CompareState; rows: CompareRow[] } {
  if (!theirs) return { state: 'theyShareNoStats', rows: [] };
  const mineById = new Map((mine?.games ?? []).map((game) => [game.canonicalId, game]));
  const rows = theirs.games
    .filter((game) => owned.has(game.canonicalId))
    .map((game): CompareRow => {
      const mineGame = mineById.get(game.canonicalId);
      const mineRare = mineGame?.rare ? new Set(mineGame.rare.map((item) => item.id)) : null;
      const mineSide = sideOf(mineGame);
      const theirSide = sideOf(game);
      return {
        canonicalId: game.canonicalId,
        name: titles.get(game.canonicalId) ?? cleanText(game.name),
        mine: mineSide,
        theirs: theirSide,
        rare: (game.rare ?? []).map((item) => ({
          id: item.id,
          name: cleanText(item.name),
          percent: item.percent,
          mineHas: mineRare ? mineRare.has(item.id) : null,
        })),
        lead: mineSide.seconds === theirSide.seconds ? 'tie' : mineSide.seconds > theirSide.seconds ? 'me' : 'them',
      };
    })
    .sort(
      (a, b) =>
        b.mine.seconds + b.theirs.seconds - (a.mine.seconds + a.theirs.seconds) || a.name.localeCompare(b.name),
    )
    .slice(0, MAX_COMPARE_ROWS);
  return { state: rows.length === 0 ? 'noSharedGames' : 'ready', rows };
}

/** "0m", "45m", "12h 05m". */
export const formatSeconds = (seconds: number): string => formatPlaytime(Math.floor(Math.max(0, seconds) / 60));
