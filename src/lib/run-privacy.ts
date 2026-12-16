// Play privately as a run attribute: `private: "true"` on, the key removed off. Never
// `private: "false"`: a run that is not private has no such attribute.

export const PRIVATE_KEY = 'private';

/** Whether a run's attributes make it private. */
export const isPrivate = (attributes: Record<string, string>): boolean =>
  attributes[PRIVATE_KEY] === 'true';

/** The change that turns Play privately on or off. */
export const privateChange = (on: boolean): Record<string, string | null> => ({
  [PRIVATE_KEY]: on ? 'true' : null,
});
