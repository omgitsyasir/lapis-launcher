// How this launcher reaches other devices: STUN, IPv6, and whether it helps others connect.
// Mirrors src-tauri/src/p2p/connection_*.rs; saved per launcher, never synced.

export interface ConnectionSettings {
  /** An empty list is allowed: the user cleared it. */
  stunServers: string[];
  ipv6: boolean;
  /** Lets the user's own devices use this one for discovery and relay. */
  helpDevices: boolean;
  /** Nested under helpDevices: also paired friends (only the two capabilities, never a role). */
  helpFriends: boolean;
  /** Bytes per second, per requesting peer and direction. 0 means unlimited (an explicit choice). */
  relayMaxBytesPerSec: number;
  /** Advanced: extra discovery servers, `https://host[:port]/?id=<server DeviceID>`. */
  discoveryServers: string[];
  /** Advanced: extra relays, `relay://host:port/?id=<DeviceID>` or `dynamic+https://host/path`. */
  relays: string[];
}

export interface ConnectionSettingsView {
  settings: ConnectionSettings;
  defaults: ConnectionSettings;
}

export interface ConnectionSaveResult {
  settings: ConnectionSettings;
  /** STUN, IPv6 and custom servers apply only after `p2pConnectionRestart`. */
  restartNeeded: boolean;
}

export interface NatMapping {
  method: 'stun' | 'upnp' | 'natpmp' | string;
  protocol: string;
  internal: string;
  external: string;
  expiresAt: string | null;
}

export interface DiscoveryServerStatus {
  url: string;
  announce: boolean;
  lookup: boolean;
  lastAnnounce: string | null;
  error: string | null;
}

/** Reserved for p2p v0.2.0; always `[]` on v0.1.0. */
export interface ListenError {
  address: string;
  reason: string;
  message: string;
  fallback: string | null;
}

export type Ipv6State = 'off' | 'listening' | 'unavailable';
export type Ipv6Reason = 'no-address' | 'bind-failed' | 'daemon-refused';

export interface Ipv6Status {
  setting: boolean;
  state: Ipv6State;
  reason: Ipv6Reason | null;
  address: string | null;
}

export interface ConnectionStatus {
  running: boolean;
  listen: string[];
  externalAddresses: string[];
  natMappings: NatMapping[];
  relay: string | null;
  globalDiscovery: DiscoveryServerStatus[];
  lanDiscovery: boolean;
  ipv6: Ipv6Status;
  listenErrors: ListenError[];
  restartNeeded: boolean;
  /** What is applied, from the saved settings. */
  helping: { devices: boolean; friends: boolean };
}

export interface ConnectionApi {
  p2pConnectionSettings(): Promise<ConnectionSettingsView>;
  /** Refuses a bad entry with `p2p.connection-invalid` and saves nothing. */
  p2pConnectionSetSettings(settings: ConnectionSettings): Promise<ConnectionSaveResult>;
  /** Never fails because the daemon is stopped: that is `running: false`. */
  p2pConnectionStatus(): Promise<ConnectionStatus>;
  /** Stops the daemon and starts it again so start-time settings apply. */
  p2pConnectionRestart(): Promise<void>;
}
