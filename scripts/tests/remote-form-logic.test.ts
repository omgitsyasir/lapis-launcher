import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fieldsOf, initialDraft } from '../../src/lib/config-schema.ts';
import {
  advancedFields, buildRemoteConfig, clientIdChanged, encryptionChoice, fieldErrors, fieldsForKind,
  isOAuthKind, kindName, kindsFromSchema, pathsOf, pointerKey, showClientId,
} from '../../src/lib/remote-form-logic.ts';
import { STORE_SCHEMA } from '../../src/lib/adapter/mock-sync-schema.ts';

const schema = STORE_SCHEMA.instanceSchema;

test('kinds come from the backend choice, in its order, with friendly names', () => {
  assert.deepEqual(kindsFromSchema(schema).map((k) => [k.id, k.name]), [
    ['s3', 'S3-compatible storage'], ['gdrive', 'Google Drive'], ['onedrive', 'OneDrive'],
    ['dropbox', 'Dropbox'], ['webdav', 'WebDAV'], ['fs', 'Local or network folder'],
  ]);
  assert.equal(kindName('fs'), 'Local or network folder');
  assert.equal(kindName('new-one'), 'new-one');
});

test('kinds also read a oneOf of consts, and none without a backend', () => {
  const oneOf = { properties: { backend: { oneOf: [{ const: 'gdrive' }, { const: 'fs' }, { title: 'x' }] } } };
  assert.deepEqual(kindsFromSchema(oneOf).map((k) => k.id), ['gdrive', 'fs']);
  assert.deepEqual(kindsFromSchema({ properties: {} }), []);
  assert.deepEqual(kindsFromSchema(null), []);
});

test('each kind shows its own fields; its required ones come from the kind', () => {
  const keys = (kind: string) => fieldsForKind(schema, kind).map((f) => f.key);
  assert.deepEqual(keys('s3'), ['bucket', 'region', 'endpoint', 'accessKeyId', 'secretAccessKey', 'virtualHostStyle', 'root']);
  assert.deepEqual(keys('webdav'), ['endpoint', 'username', 'password', 'root']);
  assert.deepEqual(keys('fs'), ['root']);
  assert.deepEqual(keys('gdrive'), []);
  const s3 = fieldsForKind(schema, 's3');
  assert.deepEqual(s3.filter((f) => f.required).map((f) => f.key), ['bucket']);
  assert.equal(s3.find((f) => f.key === 'secretAccessKey')?.kind, 'secret');
  assert.equal(s3.find((f) => f.key === 'virtualHostStyle')?.kind, 'toggle');
  assert.deepEqual(fieldsForKind(schema, 'fs').filter((f) => f.required).map((f) => f.key), ['root']);
  assert.deepEqual(fieldsForKind(schema, 'webdav').filter((f) => f.required).map((f) => f.key), ['endpoint']);
});

test('the OAuth client fields belong to the browser sign-in kinds only', () => {
  assert.deepEqual(advancedFields(schema, 'gdrive').map((f) => f.key), ['clientId', 'clientSecret']);
  assert.deepEqual(advancedFields(schema, 's3'), []);
  assert.equal(isOAuthKind('dropbox'), true);
  assert.equal(isOAuthKind('s3'), false);
});

test('the client-id field shows only when the build has no client, or the remote has one', () => {
  const build = { gdrive: true, onedrive: false, dropbox: true };
  assert.equal(showClientId('gdrive', build), false);
  assert.equal(showClientId('onedrive', build), true);
  assert.equal(showClientId('gdrive', build, true), true);
  assert.equal(showClientId('s3', build), false);
  assert.equal(showClientId('s3', build, true), false);
  assert.equal(showClientId('onedrive', null), false);
});

test('encryption: the schema choice, defaulting to on', () => {
  assert.deepEqual(encryptionChoice(schema), {
    options: ['xchacha20poly1305-argon2id', 'none'], fallback: 'xchacha20poly1305-argon2id',
  });
  assert.equal(encryptionChoice({ properties: {} }), null);
});

test('changing a client id is a change; empty and missing are the same', () => {
  assert.equal(clientIdChanged(undefined, ''), false);
  assert.equal(clientIdChanged('a', 'a'), false);
  assert.equal(clientIdChanged(undefined, 'a'), true);
  assert.equal(clientIdChanged('a', undefined), true);
});

test('data.paths become field errors; other paths are left to the message', () => {
  assert.equal(pointerKey('/bucket'), 'bucket');
  assert.equal(pointerKey('/a~1b/c'), 'a/b');
  assert.equal(pointerKey('/a~0b'), 'a~b');
  const fields = fieldsForKind(schema, 's3');
  assert.deepEqual(Object.keys(fieldErrors(['/bucket', '/region', '/backend', '/nope'], fields)).sort(), ['bucket', 'region']);
  assert.deepEqual(fieldErrors([], fields), {});
  assert.deepEqual(pathsOf({ code: 'sync.invalidRemoteConfig', data: { paths: ['/bucket', 4] } }), ['/bucket']);
  assert.deepEqual(pathsOf({ code: 'sync.remoteFailed', data: { paths: ['/bucket'] } }), []);
  assert.deepEqual(pathsOf({ code: 'sync.invalidRemoteConfig' }), []);
  assert.deepEqual(pathsOf(null), []);
});

test('the config to send: typed fields, the kind and encryption; empty optionals and untouched secrets out', () => {
  const fields = fieldsForKind(schema, 's3');
  const draft = { bucket: 'saves', region: '', endpoint: 'https://r2.example', virtualHostStyle: false };
  const config = buildRemoteConfig({
    kind: 's3', fields, draft, encryption: 'none',
    secretEdits: { secretAccessKey: { kind: 'set', value: 'shh' } },
  });
  assert.deepEqual(config, {
    bucket: 'saves', endpoint: 'https://r2.example', virtualHostStyle: false, secretAccessKey: 'shh',
    backend: 's3', encryption: 'none',
  });
  const untouched = buildRemoteConfig({ kind: 's3', fields, draft, encryption: null, secretEdits: {} });
  assert.equal('secretAccessKey' in untouched, false);
  assert.equal('encryption' in untouched, false);
  const cleared = buildRemoteConfig({ kind: 's3', fields, draft, encryption: null, secretEdits: { secretAccessKey: { kind: 'clear' } } });
  assert.equal(cleared.secretAccessKey, null);
});

test('editing starts from the stored config; secrets are never shown', () => {
  const fields = [...fieldsForKind(schema, 's3'), ...fieldsOf(null)];
  const draft = initialDraft(fields, { backend: 's3', bucket: 'b', region: 'eu', secretAccessKey: 'leak' });
  assert.equal(draft.bucket, 'b');
  assert.equal('secretAccessKey' in draft, false);
});
