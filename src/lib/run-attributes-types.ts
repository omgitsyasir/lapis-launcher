// Run attributes: opaque string key/values on a live run. The launcher sends only
// `private: "true"` (Play privately) and never `private: "false"`: a run that is not private
// has no attributes.

export interface RunAttributesApi {
  /** The attributes of the game's live run. Errors: `game.notRunning`. */
  runAttributes(gameId: string): Promise<Record<string, string>>;
  /** Sets (a string) or removes (`null`) attributes of a running game, all or nothing, and
   *  resolves to the whole map. Errors: `game.notRunning`, `run.invalidAttribute`
   *  (`data.paths`). Emits `runAttributesChanged` when something changed. */
  setRunAttributes(
    gameId: string,
    changes: Record<string, string | null>,
  ): Promise<Record<string, string>>;
}
