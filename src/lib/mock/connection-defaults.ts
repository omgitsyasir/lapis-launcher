// The mock's copy of the Rust constants in src-tauri/src/p2p/connection_settings.rs.
// scripts/tests/connection-defaults.test.ts fails when the two drift.

export const MOCK_DEFAULT_STUN_SERVERS = [
  'stun.cloudflare.com:3478',
  'stun.l.google.com:19302',
  'global.stun.twilio.com:3478',
];

/** 1 MB/s per requesting peer and direction; 0 means unlimited. */
export const MOCK_DEFAULT_RELAY_BYTES_PER_SEC = 1_000_000;
