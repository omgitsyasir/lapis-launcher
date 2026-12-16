// Pure logic over the engine registry: which providers exist, and the requests built from
// them. No vendor is named here; every namespace and driver comes from a capability key.

import type { CapabilityDto, RegistryDto, TransferRequestDto } from './registry-types';
import type { EngineError } from './types';

export interface AcquisitionProvider {
  key: string;
  driverKey: string;
  extensionId: string;
}

const METADATA = 'metadata:';
/** Peer offers drive this one; it is not a source to pick for a game. */
const OFFER_DRIVEN = new Set(['acquisition:p2p']);

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

/** `steam` of `metadata:steam`; other keys have none. */
export function metadataNamespace(key: string): string | null {
  const ns = key.startsWith(METADATA) ? key.slice(METADATA.length) : '';
  return ns || null;
}

/** Metadata namespaces in registry order, without repeats. */
export function metadataNamespaces(reg: RegistryDto): string[] {
  const found = reg.metadata.map((cap) => metadataNamespace(cap.key));
  return [...new Set(found.filter((ns): ns is string => ns !== null))];
}

/** The saved choice while it is still listed, else the first, else none. */
export function pickNamespace(namespaces: string[], saved: string | null): string | null {
  if (saved !== null && namespaces.includes(saved)) return saved;
  return namespaces[0] ?? null;
}

/** An overlay entry whose pack declares itself an emulator; the key's name means nothing. */
export const isEmulatorEntry = (capability: CapabilityDto): boolean =>
  capability.role === 'emulator';

/** The ids of the enabled emulator packs, in registry order. */
export const emulatorIds = (reg: RegistryDto): string[] =>
  reg.overlay.filter(isEmulatorEntry).map((capability) => capability.extensionId);

/** Sources the user can acquire a game from. */
export function acquisitionProviders(reg: RegistryDto): AcquisitionProvider[] {
  const seen = new Set<string>();
  const found: AcquisitionProvider[] = [];
  for (const cap of reg.acquisition) {
    const driverKey = cap.key.slice(cap.key.indexOf(':') + 1);
    if (OFFER_DRIVEN.has(cap.key) || !driverKey || seen.has(cap.key)) continue;
    seen.add(cap.key);
    found.push({ key: cap.key, driverKey, extensionId: cap.extensionId });
  }
  return found;
}

/** `igdb` -> `Igdb`, `my-store` -> `My Store`. */
export function providerLabel(namespace: string): string {
  return namespace
    .split('-')
    .filter(Boolean)
    .map((word) => word[0].toUpperCase() + word.slice(1))
    .join(' ');
}

const ABSOLUTE = /^(?:[a-zA-Z]:[\\/]|\\\\|\/)/;

/** An acquisition request for a game; the destination must be an absolute path. */
export function acquireRequest(
  game: { canonicalId: string; title: string },
  driverKey: string,
  destination: string,
): TransferRequestDto {
  const folder = destination.trim();
  if (!folder || !ABSOLUTE.test(folder)) {
    fail('transfer.badDestination', 'Choose a full folder path to install into.');
  }
  return {
    canonicalId: game.canonicalId,
    title: game.title,
    source: {
      kind: 'Depot',
      driverKey,
      scope: '',
      externalKey: game.canonicalId.slice(game.canonicalId.indexOf(':') + 1),
      label: null,
      manifestHash: null,
    },
    driverKey,
    kind: 'Depot',
    destination: folder,
  };
}
