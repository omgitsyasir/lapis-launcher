// The mock engine's per-extension config: the schema a manifest declares, a stored value,
// and the engine's checks (a subset of core's `validate_config`, with its messages).
// Differences from the engine: patterns use JS regex syntax (one JS cannot compile is not
// checked), and the schemas are fixed stand-ins (mock/extension-configs.ts).

import type { ConfigSchema, ExtensionConfigApi, ExtensionConfigDto } from '../extension-types';
import { MOCK_CONFIG_SCHEMAS } from '../mock/extension-configs.ts';
import type { EngineError, EngineEvent, ExtensionsOverview } from '../types';

type Json = Record<string, unknown>;

const MAX_LISTED = 20;

const fail = (code: string, message: string): never => {
  throw { code, message } satisfies EngineError;
};

const isObject = (value: unknown): value is Json =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

const escape = (name: string) => name.replace(/~/g, '~0').replace(/\//g, '~1');

function isType(value: unknown, kind: string): boolean {
  switch (kind) {
    case 'object': return isObject(value);
    case 'array': return Array.isArray(value);
    case 'string': return typeof value === 'string';
    case 'number': return typeof value === 'number';
    case 'integer': return typeof value === 'number' && Number.isInteger(value);
    case 'boolean': return typeof value === 'boolean';
    default: return false;
  }
}

function checkText(schema: Json, text: string, say: (reason: string) => void): void {
  const length = [...text].length;
  if (typeof schema.minLength === 'number' && length < schema.minLength) {
    say(`must have at least ${schema.minLength} characters`);
  }
  if (typeof schema.maxLength === 'number' && length > schema.maxLength) {
    say(`must have at most ${schema.maxLength} characters`);
  }
  if (typeof schema.pattern === 'string') {
    try {
      if (!new RegExp(schema.pattern).test(text)) say('must match the pattern');
    } catch {
      // Rust regex syntax JS cannot read: the engine would check it, the mock does not.
    }
  }
}

function check(schema: Json, value: unknown, path: string, found: string[]): void {
  const say = (reason: string) => found.push(`${path || '/'}: ${reason}`);
  if (typeof schema.type === 'string' && !isType(value, schema.type)) {
    const article = ['object', 'array', 'integer'].includes(schema.type) ? 'an' : 'a';
    say(`must be ${article} ${schema.type}`);
    return;
  }
  if (Array.isArray(schema.enum) && !schema.enum.includes(value)) say('must be one of the listed values');
  if (typeof value === 'number') {
    if (typeof schema.minimum === 'number' && value < schema.minimum) say(`must be at least ${schema.minimum}`);
    if (typeof schema.maximum === 'number' && value > schema.maximum) say(`must be at most ${schema.maximum}`);
  }
  if (typeof value === 'string') checkText(schema, value, say);
  if (isObject(value)) {
    const required = Array.isArray(schema.required) ? schema.required : [];
    for (const name of required) {
      if (typeof name === 'string' && !(name in value)) found.push(`${path}/${escape(name)}: is required`);
    }
    for (const [name, sub] of Object.entries(isObject(schema.properties) ? schema.properties : {})) {
      if (name in value && isObject(sub)) check(sub, value[name], `${path}/${escape(name)}`, found);
    }
  }
}

/** Each problem as `<JSON pointer>: <reason>`; empty when the value fits. */
export function validateConfig(schema: ConfigSchema, value: unknown): string[] {
  const found: string[] = [];
  check(schema, value, '', found);
  if (found.length === 0 && !isObject(value)) found.push('/: must be an object');
  return found;
}

const properties = (schema: ConfigSchema): [string, Json][] =>
  Object.entries(schema.properties ?? {}).filter((entry): entry is [string, Json] => isObject(entry[1]));

/** Every missing property that declares a default filled in. */
export function withDefaults(schema: ConfigSchema, value: Json): Json {
  const filled: Json = { ...value };
  for (const [name, sub] of properties(schema)) {
    if (!(name in filled) && 'default' in sub) filled[name] = sub.default;
  }
  return filled;
}

/** Without any property whose schema has `format: "secret"`. */
export function withoutSecrets(schema: ConfigSchema, value: Json): Json {
  const kept: Json = { ...value };
  for (const [name, sub] of properties(schema)) {
    if (sub.format === 'secret') delete kept[name];
  }
  return kept;
}

/** At most 20 problems, with a note of how many more there were. */
function listed(problems: string[]): string[] {
  if (problems.length <= MAX_LISTED) return problems;
  return [...problems.slice(0, MAX_LISTED), `and ${problems.length - MAX_LISTED} more`];
}

const secretNames = (schema: ConfigSchema): string[] =>
  properties(schema).filter(([, sub]) => sub.format === 'secret').map(([name]) => name);

export function createMockExtensionConfig(host: {
  overview: ExtensionsOverview;
  emit: (event: EngineEvent) => void;
  /** Whether the system keychain works; default true. When false, setting or clearing a secret
   *  fails like the engine's `extension.secretStoreUnavailable`. */
  secretStoreAvailable?: boolean;
  /** Standing problems by extension id, shown as `problem` on a read. */
  problems?: Record<string, Pick<EngineError, 'code' | 'message'>>;
}): ExtensionConfigApi {
  const stored = new Map<string, Json>();
  // Secrets stay in memory, by extension id and JSON pointer, and are never returned.
  const secrets = new Map<string, string>();
  const available = host.secretStoreAvailable !== false;
  const secretKey = (id: string, name: string) => `${id}\u0000/${escape(name)}`;

  const known = (id: string) =>
    host.overview.extensions.find((item) => item.id.toLowerCase() === id.toLowerCase()) ??
    fail('extension.notFound', `no extension '${id}' is installed`);

  function read(id: string): ExtensionConfigDto {
    const extension = known(id);
    const schema = MOCK_CONFIG_SCHEMAS[extension.id] ?? null;
    if (!schema) return { schema: null, value: {}, secretsSet: [], secretStoreAvailable: true };
    const value = withoutSecrets(schema, withDefaults(schema, stored.get(extension.id) ?? {}));
    const secretsSet = available
      ? secretNames(schema).filter((name) => secrets.has(secretKey(extension.id, name))).map((name) => `/${escape(name)}`).sort()
      : [];
    // Only a schema with a secret field depends on the keychain.
    const usable = available || secretNames(schema).length === 0;
    const problem = host.problems?.[extension.id];
    return structuredClone({ schema, value, secretsSet, secretStoreAvailable: usable, ...(problem ? { problem } : {}) });
  }

  return {
    extensionConfig: async (id) => read(id),
    setExtensionConfig: async (id, value) => {
      const extension = known(id);
      const schema = MOCK_CONFIG_SCHEMAS[extension.id];
      if (!schema) fail('extension.noConfig', `extension '${extension.id}' has no config`);
      // Like core's `split_secrets`: a string sets, `null` clears, an absent member is untouched.
      const given: Json = isObject(value) ? { ...value } : {};
      const clears: string[] = [];
      for (const name of secretNames(schema)) {
        if (given[name] === null) {
          clears.push(name);
          delete given[name];
        }
      }
      const setting = secretNames(schema).filter((name) => typeof given[name] === 'string');
      if (!available && (clears.length > 0 || setting.length > 0)) {
        fail('extension.secretStoreUnavailable', 'the system keychain is unavailable');
      }
      const problems = validateConfig(schema, isObject(value) ? given : value);
      if (problems.length) {
        fail('extension.invalidConfig', `invalid config for extension '${extension.id}': ${listed(problems).join('; ')}`);
      }
      for (const name of clears) secrets.delete(secretKey(extension.id, name));
      for (const name of setting) secrets.set(secretKey(extension.id, name), String(given[name]));
      stored.set(extension.id, structuredClone(withoutSecrets(schema, given)));
      host.emit({ type: 'extensionConfigChanged', id: extension.id });
      return read(extension.id);
    },
  };
}
