// One activity line per open save conflict. A conflict can arrive twice, as the local
// `saveConflict` and as sync's `conflictDetected` (which has an id, while `saveConflict` has
// none), so a game is logged once until its conflict is resolved.

export class ConflictLog {
  #open = new Set<string>();

  /** True the first time a game's open conflict is seen. */
  first(gameId: string): boolean {
    if (this.#open.has(gameId)) return false;
    this.#open.add(gameId);
    return true;
  }

  /** The game's conflict was resolved: a later one is logged again. */
  resolved(gameId: string): void {
    this.#open.delete(gameId);
  }
}
