// The launcher's host setting for friend toasts inside a running game (the HUD has no setting).

export const TOASTS_IN_GAME_KEY = 'friends.toastsInGame';

/** On unless the stored value is exactly `false`. */
export const toastsInGame = (settings: Record<string, unknown>): boolean => settings[TOASTS_IN_GAME_KEY] !== false;

export const toastsChange = (on: boolean): Record<string, unknown> => ({ [TOASTS_IN_GAME_KEY]: on });
