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

/** One property of a `configSchema`: the JSON Schema subset the settings form understands. */
export interface ConfigProperty {
  type?: string;
  title?: string;
  description?: string;
  default?: unknown;
  enum?: unknown[];
  /** `secret` marks a value the engine never stores. */
  format?: string;
  minimum?: number;
  maximum?: number;
  minLength?: number;
  maxLength?: number;
  pattern?: string;
  [other: string]: unknown;
}

/** An extension's `configSchema` as its manifest declares it. */
export interface ConfigSchema {
  type?: string;
  properties?: Record<string, ConfigProperty>;
  required?: string[];
  [other: string]: unknown;
}

/** The schema (`null` when the extension has no settings) and its effective config: defaults
 *  filled in, secrets left out. */
export interface ExtensionConfigDto {
  schema: ConfigSchema | null;
  value: Record<string, unknown>;
  /** JSON pointers (`/webApiKey`, sorted) of the secrets that hold a value; values never leave. */
  secretsSet: string[];
  /** The system keychain can be used; when false secrets cannot be set or cleared. */
  secretStoreAvailable: boolean;
  /** The extension's own standing problem (`lapis-discord`: `discord.application-id-missing`); absent when it is fine. */
  problem?: Pick<EngineError, 'code' | 'message'> | null;
}

/** Engine errors: extension.notFound, extension.noConfig, extension.invalidConfig (the message
 *  lists each failing JSON pointer), extension.secretStoreUnavailable (a secret was set or
 *  cleared while the keychain is unusable; nothing was stored). */
export interface ExtensionConfigApi {
  extensionConfig(id: string): Promise<ExtensionConfigDto>;
  /** Replaces the config; returns what is stored now. Emits `extensionConfigChanged`. For a
   *  secret member a string sets it, `null` clears it and an absent member leaves it. */
  setExtensionConfig(id: string, value: Record<string, unknown>): Promise<ExtensionConfigDto>;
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

/** One extension's settings for one game: the keys the game sets itself; any other key
 *  inherits the extension's own config. Errors: `game.notFound`, `extension.notFound`,
 *  `extension.noGameSettings`, and `extension.invalidGameSettings` on a write (`data.paths`
 *  lists the failing JSON pointers). Writes emit `gameExtensionSettingsChanged`. */
export interface GameExtensionSettingsApi {
  gameExtensionSettings(gameId: string, extensionId: string): Promise<Record<string, unknown>>;
  /** Replaces the whole set (an empty object means all defaults); returns what is stored. */
  setGameExtensionSettings(
    gameId: string,
    extensionId: string,
    values: Record<string, unknown>,
  ): Promise<Record<string, unknown>>;
  /** The game's keys laid over the extension's own config: what the extension acts on. */
  effectiveGameExtensionSettings(gameId: string, extensionId: string): Promise<Record<string, unknown>>;
}
