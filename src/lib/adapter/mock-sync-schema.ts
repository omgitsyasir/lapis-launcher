// The mock's stand-in for the `lapis-remote-store` manifest: its instance schema as 0.1.0-beta.1
// declares it, and what a config of each backend needs before it works.

import type { RemoteSchema, RemoteStatus } from '../sync-types';

export const STORE_EXTENSION = 'lapis-remote-store';

export const SECRET_KEYS = ['secretAccessKey', 'password', 'clientSecret'];

const text = (title: string, description: string, more: Record<string, unknown> = {}) => ({
  type: 'string', title, description, ...more,
});

export const STORE_SCHEMA: RemoteSchema = {
  instanceSchema: {
    type: 'object',
    required: ['backend'],
    properties: {
      backend: {
        type: 'string', title: 'Storage', enum: ['s3', 'gdrive', 'onedrive', 'dropbox', 'webdav', 'fs'],
        description: 'Where the data lives: s3 (Amazon S3 or an S3-compatible store), gdrive, onedrive, dropbox, webdav, or fs (a local or network folder).',
      },
      accessKeyId: text('Access key id', 'S3 only.'),
      bucket: text('Bucket', 'S3 only.'),
      clientId: text('OAuth client id (advanced)', "Google Drive, OneDrive, Dropbox: overrides the host's client. Leave empty normally.", { maxLength: 256 }),
      clientSecret: text('OAuth client secret (advanced)', 'Only with your own client id.', { format: 'secret', maxLength: 512 }),
      encryption: {
        type: 'string', title: 'Encryption', enum: ['xchacha20poly1305-argon2id', 'none'],
        default: 'xchacha20poly1305-argon2id',
        description: 'Client-side encryption with a passphrase (default). none stores plaintext.',
      },
      endpoint: text('Endpoint', 'S3 (optional) and WebDAV (required): an https URL (http only for localhost).'),
      password: text('Password', 'WebDAV only.', { format: 'secret' }),
      region: text('Region', 'S3 only; auto for Cloudflare R2, us-east-1 for MinIO.'),
      root: text('Folder', 'Optional folder in the storage; required for fs.'),
      secretAccessKey: text('Secret access key', 'S3 only.', { format: 'secret' }),
      username: text('User name', 'WebDAV only.'),
      virtualHostStyle: { type: 'boolean', title: 'Virtual-host style', default: false, description: 'S3 only.' },
    },
  },
};

const OAUTH = ['gdrive', 'onedrive', 'dropbox'];
const REQUIRED: Record<string, string[]> = { s3: ['bucket'], webdav: ['endpoint'], fs: ['root'] };

const blank = (value: unknown) => typeof value !== 'string' || value.trim() === '';

/** JSON pointers of what the config lacks: the backend itself, and what its kind needs. */
export function missingPaths(config: Record<string, unknown>): string[] {
  const backend = config.backend;
  const kinds = STORE_SCHEMA.instanceSchema.properties?.backend?.enum ?? [];
  if (typeof backend !== 'string' || !kinds.includes(backend)) return ['/backend'];
  return (REQUIRED[backend] ?? []).filter((key) => blank(config[key])).map((key) => `/${key}`);
}

/** Whether the config (with its stored secrets named by `secretsSet`) has the keys it needs. */
export function hasKeys(config: Record<string, unknown>, secretsSet: string[]): boolean {
  switch (config.backend) {
    case 's3':
      return !blank(config.accessKeyId) && secretsSet.includes('/secretAccessKey');
    case 'webdav':
      return !blank(config.username) && secretsSet.includes('/password');
    default:
      return true;
  }
}

/** Where a remote starts: sign in, enter keys, or (when it works) set a passphrase first. */
export function startStatus(config: Record<string, unknown>, secretsSet: string[]): RemoteStatus {
  const backend = String(config.backend);
  if (OAUTH.includes(backend)) return { state: 'authRequired', action: 'authorize', code: 'remote.auth-required' };
  if (!hasKeys(config, secretsSet)) {
    return {
      state: 'authRequired', action: 'editConfig', code: 'remote.missing-keys',
      message: 'This storage needs its keys.',
    };
  }
  return readyStatus(config);
}

/** A working remote; an encrypted one first asks for its passphrase. */
export const readyStatus = (config: Record<string, unknown>): RemoteStatus =>
  config.encryption === 'none'
    ? { state: 'ok' }
    : { state: 'locked', action: 'create', code: 'remote.passphrase-needed' };
