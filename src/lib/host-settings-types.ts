// Host settings: a small key/value store the launcher keeps in step across a user's devices
// (core's sync). Today only appearance uses it, under keys starting `appearance.`.

export interface HostSettingsApi {
  /** Every stored key and its value. */
  hostSettings(): Promise<Record<string, unknown>>;
  /** Sets each key in `changes`; a `null` value removes the key. Resolves to the stored result.
   *  Errors: `settings.invalid`, `settings.tooLarge` (over 256 keys, or a value over 16 KiB). */
  setHostSettings(changes: Record<string, unknown | null>): Promise<Record<string, unknown>>;
}
