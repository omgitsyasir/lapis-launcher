// The "Add a remote" form: which kinds a remote extension offers, which fields each kind shows,
// where the engine's field errors land and what config to send. Pure.

import { buildValue, fieldsOf, type ConfigField, type SecretEdit } from './config-schema.ts';
import type { ConfigProperty, ConfigSchema } from './extension-types';
import { OAUTH_PROVIDERS, PROVIDER_NAMES, type Provider } from './sync-logic.ts';
import type { OAuthProviders } from './sync-types';

export interface KindOption {
  id: string;
  name: string;
}

/** What each kind asks for, in order, and what it cannot work without. The schema is flat, so
 *  which fields belong to a kind is the launcher's knowledge; the schema supplies their types. */
const KIND_FIELDS: Record<string, { fields: string[]; required: string[] }> = {
  s3: {
    fields: ['bucket', 'region', 'endpoint', 'accessKeyId', 'secretAccessKey', 'virtualHostStyle', 'root'],
    required: ['bucket'],
  },
  webdav: { fields: ['endpoint', 'username', 'password', 'root'], required: ['endpoint'] },
  fs: { fields: ['root'], required: ['root'] },
};

/** Only for the kinds that sign in through the browser. */
const ADVANCED_FIELDS = ['clientId', 'clientSecret'];

export const isOAuthKind = (kind: string): boolean => (OAUTH_PROVIDERS as readonly string[]).includes(kind);

export const kindName = (kind: string): string => PROVIDER_NAMES[kind as Provider] ?? kind;

/** The kinds in the schema's `backend` choice (an `enum`, or a `oneOf` of `const`s), in its order. */
export function kindsFromSchema(schema: ConfigSchema | null): KindOption[] {
  const backend = schema?.properties?.backend as ConfigProperty | undefined;
  if (!backend) return [];
  const values: unknown[] = Array.isArray(backend.enum)
    ? backend.enum
    : Array.isArray(backend.oneOf)
      ? backend.oneOf.map((item) => (item as { const?: unknown }).const)
      : [];
  return values
    .filter((value): value is string => typeof value === 'string')
    .map((id) => ({ id, name: kindName(id) }));
}

/** The fields a kind shows, with the kind's own idea of which are required. */
export function fieldsForKind(schema: ConfigSchema | null, kind: string): ConfigField[] {
  const wanted = KIND_FIELDS[kind];
  if (!wanted) return [];
  const all = fieldsOf(schema);
  return wanted.fields
    .map((key) => all.find((field) => field.key === key))
    .filter((field): field is ConfigField => field !== undefined)
    .map((field) => ({ ...field, required: wanted.required.includes(field.key) }));
}

/** The OAuth client fields, only for a kind that signs in through the browser. */
export function advancedFields(schema: ConfigSchema | null, kind: string): ConfigField[] {
  if (!isOAuthKind(kind)) return [];
  return fieldsOf(schema).filter((field) => ADVANCED_FIELDS.includes(field.key));
}

/** The client-id field shows when this build has no client of its own for the provider, or the
 *  remote already carries one. */
export function showClientId(kind: string, providers: OAuthProviders | null, hasClientId = false): boolean {
  if (!isOAuthKind(kind)) return false;
  if (hasClientId) return true;
  return providers !== null && providers[kind as keyof OAuthProviders] === false;
}

/** The encryption field, when the schema has one: its values and its default. */
export function encryptionChoice(schema: ConfigSchema | null): { options: string[]; fallback: string } | null {
  const property = schema?.properties?.encryption as ConfigProperty | undefined;
  if (!property || !Array.isArray(property.enum)) return null;
  const options = property.enum.filter((value): value is string => typeof value === 'string');
  const fallback = typeof property.default === 'string' ? property.default : (options[0] ?? '');
  return options.length > 0 ? { options, fallback } : null;
}

/** What a typed client id changes on a remote that already has one: signing in again. */
export const clientIdChanged = (current: unknown, next: unknown): boolean =>
  (typeof current === 'string' ? current : '') !== (typeof next === 'string' ? next : '');

/** The first segment of a JSON pointer (`/bucket` is `bucket`, `/a~1b` is `a/b`). */
export function pointerKey(pointer: string): string {
  const first = pointer.replace(/^\//, '').split('/')[0] ?? '';
  return first.replace(/~1/g, '/').replace(/~0/g, '~');
}

/** The pointers `sync.invalidRemoteConfig` lists in `data.paths`; none for any other error. */
export function pathsOf(error: { code: string; data?: unknown } | null): string[] {
  if (!error || error.code !== 'sync.invalidRemoteConfig') return [];
  const paths = (error.data as { paths?: unknown } | undefined)?.paths;
  return Array.isArray(paths) ? paths.filter((path): path is string => typeof path === 'string') : [];
}

/** Which form field each failing pointer belongs to. A pointer that is no field of this form
 *  (such as `/backend`) is left out; the engine's message is shown above the form instead. */
export function fieldErrors(paths: string[], fields: ConfigField[]): Record<string, string> {
  const known = new Set(fields.map((field) => field.key));
  const errors: Record<string, string> = {};
  for (const path of paths) {
    const key = pointerKey(path);
    if (known.has(key)) errors[key] = 'needs a valid value';
  }
  return errors;
}

/** The config to send for a kind: its typed fields, the kind itself and the encryption choice.
 *  A secret not edited is left out, so an update keeps what is stored. */
export function buildRemoteConfig(input: {
  kind: string;
  fields: ConfigField[];
  draft: Record<string, unknown>;
  secretEdits: Record<string, SecretEdit>;
  encryption: string | null;
  current?: Record<string, unknown>;
}): Record<string, unknown> {
  const { kind, fields, draft, secretEdits, encryption, current } = input;
  const value = buildValue(fields, draft, current, secretEdits);
  value.backend = kind;
  if (encryption) value.encryption = encryption;
  return value;
}

/** The name a new remote starts with. */
export const defaultName = (kind: string): string => kindName(kind);
