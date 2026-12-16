// One entry of a game's save lineage, as the engine lists it.

export interface SaveLineageEntry {
  gameId: string;
  provider: string;
  saveId: string;
  parentSaveId: string | null;
  deviceId: string | null;
  savedAt: string;
  recordedAt: string;
  note: string | null;
  /** What the player calls it. */
  label: string | null;
  sizeBytes: number | null;
  /** Set aside because a restore was about to replace it. */
  conflict: boolean;
  /** Empty for an older or remote entry. */
  categories: ('save' | 'config' | 'emulator')[];
}
