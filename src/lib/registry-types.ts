// The engine's extension registry and transfer request wire types (lapis-engine
// v0.1.0-beta.6: report.rs RegistryDto, dto.rs TransferRequestDto / EnqueueResult).

import type { TransferJob, TransferKind } from './types';

export interface CapabilityDto {
  extensionId: string;
  version: string;
  folder: string;
  /** `<kind prefix>:<key>`, e.g. `metadata:steam`. */
  key: string;
  permissions: string[];
  /** Relative to `folder`. */
  entryPoints: string[];
  /** An overlay pack's role (`patch` when its manifest names none); absent for other kinds. */
  role?: 'emulator' | 'patch' | 'mod';
  /** The canonical-id namespace an overlay pack stands in for, if it declares one. */
  emulates?: string;
  /** The pack stages its own settings at launch (lapis-engine beta.8; overlay entries only). */
  prepare?: boolean;
  /** The pack can also run without the prepare step (overlay entries only; not surfaced). */
  prepareOptional?: boolean;
}

/** Two extensions claimed one key. */
export interface ConflictDto {
  key: string;
  winner: string;
  ignored: string;
}

export interface RegistryDto {
  acquisition: CapabilityDto[];
  overlay: CapabilityDto[];
  metadata: CapabilityDto[];
  companion: CapabilityDto[];
  /** Listed, not run yet. */
  remote: CapabilityDto[];
  /** Listed, not run yet. */
  service: CapabilityDto[];
  conflicts: ConflictDto[];
}

export type GameSourceKind = 'Local' | 'Server' | 'Depot' | 'Peer' | 'Discover';

export interface GameSourceDto {
  kind: GameSourceKind;
  driverKey: string;
  scope: string;
  externalKey: string;
  label: string | null;
  manifestHash: string | null;
}

export interface TransferRequestDto {
  canonicalId: string;
  title: string;
  source: GameSourceDto;
  driverKey: string;
  kind: TransferKind;
  destination: string;
  expectedTreeHash?: string | null;
  driverState?: string | null;
  metadata?: object;
}

export interface EnqueueResult {
  job: TransferJob;
  /** The game already had this job, and nothing was added. */
  alreadyActive: boolean;
}

/** Engine errors: metadata.noProvider (see SearchApi), transfer.badDestination,
 *  transfer.unknownProvider. */
export interface RegistryApi {
  /** What the enabled extensions provide, by capability kind. */
  listRegistry(): Promise<RegistryDto>;
  enqueueTransfer(request: TransferRequestDto): Promise<EnqueueResult>;
}
