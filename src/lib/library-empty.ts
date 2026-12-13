/** True when there are games, all of them hidden, and hidden games are not shown. */
export const allHidden = (games: { hidden: boolean }[], showHidden: boolean): boolean =>
  !showHidden && games.length > 0 && games.every((game) => game.hidden);
