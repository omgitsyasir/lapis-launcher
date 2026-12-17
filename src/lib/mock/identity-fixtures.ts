// Fixed values for the mock user identity: one user, one kit, one join code.

export const FIXTURE_USER_ID = 'k7q4mzcvw3xr5tbnh2jfd6ypa4eg7ls3oaq5uivd2rwhn6xtbcyq';
export const FIXTURE_DEVICE_ID = '5b1f0c52-3c1e-4d0a-9a53-0d7a2f6c9e11';
export const FIXTURE_CREATED_AT = '2026-12-16T09:00:00.000Z';

/**
 * The kit the mock accepts, in the contract's text form: Base32, upper case, groups of 4 joined
 * by `-`, the last group a 4-character checksum. (The mock does not check the checksum.)
 */
export const FIXTURE_KIT_TEXT = 'MFRG-GZDF-MZTW-Q2LK-NNWG-23TP-JXXE-4TFN-Z2WC-IDBO-JSWI-ZLSN';
export const FIXTURE_PASSPHRASE = 'blue lantern harbour 42';

export const FIXTURE_JOIN_CODE = 'K7QMZ-3XR5T';
export const FIXTURE_JOIN_KEY = 'x25519:q3mZc0Pn8VtYw1uK5hJrB7dLs2eAfGxN4oIiTbUy6Cs';

/** The device a joining request is approved on. */
export const FIXTURE_OTHER_DEVICE = { deviceId: 'c9a2e7b4-61f3-4a8d-b0e5-7f3d1c2a8e90', name: 'Living room PC', os: 'Windows' };

export const JOIN_LIFETIME_MS = 15 * 60_000;
/** `?join=expire` lets the request run out after this long, so a preview reaches the screen. */
export const JOIN_EXPIRE_PREVIEW_MS = 8_000;
export const MIN_PASSPHRASE = 12;
