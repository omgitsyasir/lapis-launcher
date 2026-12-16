// An extension's `configSchema` as a form: which control each property gets, how typed input
// becomes a config value, and the checks the window can make before asking the engine.
// Pure. The engine checks again and its message wins (see config-problems.ts).

import type { ConfigProperty, ConfigSchema, ExtensionConfigDto } from './extension-types';

export type FieldKind = 'secret' | 'select' | 'toggle' | 'number' | 'text' | 'unsupported';

export interface ConfigField {
  key: string;
  kind: FieldKind;
  title: string;
  description: string | null;
  required: boolean;
  default: unknown;
  /** The values of an `enum`. */
  options: unknown[];
  integer: boolean;
  min: number | null;
  max: number | null;
  minLength: number | null;
  maxLength: number | null;
  pattern: string | null;
}

/** What each raw control hands over: text for most, a boolean for a toggle. */
export type RawInput = string | boolean;

/** A pending change to a secret: a new value, or removing the stored one. No edit = untouched. */
export type SecretEdit = { kind: 'set'; value: string } | { kind: 'clear' };

/** What a secret field's control needs: whether the engine holds a value, whether the keychain
 *  works, and the pending edit (none = untouched). */
export interface SecretView {
  isSet: boolean;
  available: boolean;
  edit: SecretEdit | undefined;
}

/** The JSON pointer (RFC 6901) of a top-level property, as `secretsSet` lists it. */
export const secretPointer = (key: string): string =>
  `/${key.replace(/~/g, '~0').replace(/\//g, '~1')}`;

/** Whether the engine holds a value for the secret field. The value itself is never sent. */
export function secretState(
  field: ConfigField,
  dto: Pick<ExtensionConfigDto, 'secretsSet'>,
): 'set' | 'notSet' {
  return dto.secretsSet.includes(secretPointer(field.key)) ? 'set' : 'notSet';
}

const num = (value: unknown): number | null =>
  typeof value === 'number' && Number.isFinite(value) ? value : null;

function kindOf(property: ConfigProperty): FieldKind {
  if (property.format === 'secret') return 'secret';
  if (Array.isArray(property.enum) && property.enum.length > 0) return 'select';
  switch (property.type) {
    case 'boolean':
      return 'toggle';
    case 'integer':
    case 'number':
      return 'number';
    case 'string':
      return 'text';
    default:
      return 'unsupported';
  }
}

/** The top-level properties of the schema, in declaration order. */
export function fieldsOf(schema: ConfigSchema | null): ConfigField[] {
  const required = new Set(Array.isArray(schema?.required) ? schema.required : []);
  return Object.entries(schema?.properties ?? {}).map(([key, property]) => ({
    key,
    kind: kindOf(property),
    title: typeof property.title === 'string' && property.title ? property.title : key,
    description: typeof property.description === 'string' ? property.description : null,
    required: required.has(key),
    default: property.default,
    options: Array.isArray(property.enum) ? property.enum : [],
    integer: property.type === 'integer',
    min: num(property.minimum),
    max: num(property.maximum),
    minLength: num(property.minLength),
    maxLength: num(property.maxLength),
    pattern: typeof property.pattern === 'string' ? property.pattern : null,
  }));
}

/** What the control shows for a typed value. */
export function display(value: unknown): string {
  return value === undefined || value === null ? '' : String(value);
}

/** The typed value of raw input; `undefined` for an empty optional. A number that does not
 *  parse stays text, so `checkField` can say so. */
export function fromInput(field: ConfigField, raw: RawInput): unknown {
  if (field.kind === 'toggle') return raw === true || raw === 'true';
  const text = typeof raw === 'string' ? raw : String(raw);
  if (field.kind === 'select') {
    return field.options.find((option) => String(option) === text);
  }
  if (field.kind === 'number') {
    const trimmed = text.trim();
    if (trimmed === '') return undefined;
    const parsed = Number(trimmed);
    return Number.isFinite(parsed) ? parsed : trimmed;
  }
  return text === '' ? undefined : text;
}

/** The pattern as a JS expression, or `null` when JS cannot compile it: the engine uses Rust
 *  regex syntax, so such a pattern is left to the engine. Not anchored, as in JSON Schema. */
function compiled(pattern: string | null): RegExp | null {
  if (pattern === null) return null;
  try {
    return new RegExp(pattern);
  } catch {
    return null;
  }
}

const missing = (value: unknown) => value === undefined || value === null || value === '';

/** What is wrong with `value`, in the engine's words; `null` when it fits. */
export function checkField(field: ConfigField, value: unknown): string | null {
  // A secret is only checked when a new value is typed; an untouched one keeps what is stored.
  if (missing(value)) return field.required && field.kind !== 'secret' ? 'is required' : null;
  switch (field.kind) {
    case 'select':
      return field.options.includes(value) ? null : 'must be one of the listed values';
    case 'number': {
      if (typeof value !== 'number') return `must be ${field.integer ? 'an integer' : 'a number'}`;
      if (field.integer && !Number.isInteger(value)) return 'must be an integer';
      if (field.min !== null && value < field.min) return `must be at least ${field.min}`;
      if (field.max !== null && value > field.max) return `must be at most ${field.max}`;
      return null;
    }
    case 'secret':
    case 'text': {
      if (typeof value !== 'string') return 'must be a string';
      const length = [...value].length;
      if (field.minLength !== null && length < field.minLength) {
        return `must have at least ${field.minLength} characters`;
      }
      if (field.maxLength !== null && length > field.maxLength) {
        return `must have at most ${field.maxLength} characters`;
      }
      const pattern = compiled(field.pattern);
      return pattern && !pattern.test(value) ? 'must match the pattern' : null;
    }
    default:
      return null;
  }
}

/** Every failing field of the draft by key. */
export function checkAll(
  fields: ConfigField[],
  draft: Record<string, unknown>,
  secretEdits: Record<string, SecretEdit> = {},
): Record<string, string> {
  const problems: Record<string, string> = {};
  for (const field of fields) {
    const edit = secretEdits[field.key];
    const entry = field.kind === 'secret' ? (edit?.kind === 'set' ? edit.value : undefined) : draft[field.key];
    const problem = checkField(field, entry);
    if (problem) problems[field.key] = problem;
  }
  return problems;
}

/** The draft a form starts from: the effective config, except that a secret is never shown. */
export function initialDraft(fields: ConfigField[], value: Record<string, unknown>): Record<string, unknown> {
  const draft: Record<string, unknown> = {};
  for (const field of fields) {
    if (field.kind === 'secret' || field.kind === 'unsupported') continue;
    const stored = value[field.key] ?? field.default;
    if (stored !== undefined) draft[field.key] = stored;
  }
  return draft;
}

/** The config to send. Empty optionals are left out; a property the form cannot edit keeps the
 *  value it has, since the engine replaces the whole config. A secret is sent only when edited:
 *  a typed value as the string, an explicit clear as `null`, otherwise it is absent (untouched). */
export function buildValue(
  fields: ConfigField[],
  draft: Record<string, unknown>,
  current: Record<string, unknown> = {},
  secretEdits: Record<string, SecretEdit> = {},
): Record<string, unknown> {
  const value: Record<string, unknown> = {};
  for (const field of fields) {
    if (field.kind === 'secret') {
      const edit = secretEdits[field.key];
      if (edit?.kind === 'clear') value[field.key] = null;
      else if (edit?.kind === 'set' && edit.value !== '') value[field.key] = edit.value;
      continue;
    }
    if (field.kind === 'unsupported') {
      if (current[field.key] !== undefined) value[field.key] = current[field.key];
      continue;
    }
    const entry = draft[field.key];
    if (!missing(entry)) value[field.key] = entry;
  }
  return value;
}
