// Installing and updating extensions (lapis-engine v0.1.0-beta.3 wire types).
// None of these calls trusts a publisher, approves or enables anything.

import type { EngineError, InstalledExtension } from './types';

export interface InstallSource {
  /** `owner/repo`. */
  repo: string;
  /** Exactly this release. */
  tag?: string;
  /** Only tags that start with this, for a repository holding several extensions. */
  tagPrefix?: string;
}

export interface ExtensionUpdate {
  extensionId: string;
  installedVersion: string;
  installedTag: string;
  /** `null` when the check failed. */
  latestTag: string | null;
  available: boolean;
  error: EngineError | null;
}

export interface CatalogEntry {
  id: string;
  displayName: string;
  description: string;
  repo: string;
  tagPrefix?: string;
  publisherName: string;
}

export interface ExtensionInstallApi {
  installExtension(source: InstallSource): Promise<InstalledExtension>;
  installExtensionFile(path: string): Promise<InstalledExtension>;
  checkExtensionUpdates(): Promise<ExtensionUpdate[]>;
  /** `null` when there is no newer release. */
  updateExtension(id: string): Promise<InstalledExtension | null>;
  /** `null` for a key that is not a base64 ed25519 public key. */
  publisherFingerprint(key: string): Promise<string | null>;
  /** The .zip the person picked, or `null` if they cancelled. */
  pickExtensionZip(): Promise<string | null>;
}
