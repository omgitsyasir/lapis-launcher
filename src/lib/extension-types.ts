// Installing, updating and removing extensions (lapis-engine v0.1.0-beta.6 wire types).
// Installing never enables anything.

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

export interface ExtensionInstallApi {
  installExtension(source: InstallSource): Promise<InstalledExtension>;
  installExtensionFile(path: string): Promise<InstalledExtension>;
  installExtensionFolder(path: string): Promise<InstalledExtension>;
  /** Bundled extensions refuse with `extension.bundled`; in use ones with `extension.inUse`. */
  uninstallExtension(id: string): Promise<void>;
  checkExtensionUpdates(): Promise<ExtensionUpdate[]>;
  /** `null` when there is no newer release. */
  updateExtension(id: string): Promise<InstalledExtension | null>;
  /** The .zip the person picked, or `null` if they cancelled. */
  pickExtensionZip(): Promise<string | null>;
  /** The unpacked extension folder the person picked, or `null` if they cancelled. */
  pickExtensionFolder(): Promise<string | null>;
}
