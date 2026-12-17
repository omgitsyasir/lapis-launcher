// The store-id migration wire shapes (contract p9-identity-friends.md, P9-core-04). Only the
// adapter and `store-id-migration.ts` read these; the UI reads the rows made from them there.

export type MigrationStep = 'pending' | 'snapshot' | 'rename' | 'marked' | 'done' | 'failed';

export interface MigrationDirectory {
  from: string;
  to: string;
}

/** How sure core is that a game keeps the account id inside its save files. */
export type EmbeddedCertainty = 'known' | 'likely';

export interface MigrationPlan {
  namespace: string;
  old: string;
  new: string;
  games: { gameId: string; directories: MigrationDirectory[] }[];
  embedded: { gameId: string; certainty: EmbeddedCertainty }[];
}

export interface MigrationGameReport {
  gameId: string;
  step: MigrationStep;
  snapshotId?: string;
  renamed: MigrationDirectory[];
  error?: { code: string; message: string };
}

export interface MigrationReport {
  namespace: string;
  old: string;
  new: string;
  complete: boolean;
  games: MigrationGameReport[];
}
