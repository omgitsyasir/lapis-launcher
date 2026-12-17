// Passphrases, recovery kits and join codes must not reach a log or a stored value. The
// sources are read as text, so nothing here runs the app or touches a keychain.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

const ROOT = join(import.meta.dirname, '..', '..');
const RUST_FILES = [
  'src-tauri/src/commands/user_identity.rs',
  'src-tauri/src/commands/user_documents.rs',
  'src-tauri/src/secret_scope.rs',
];

const LOGS_OR_PANICS = /\b(println!|eprintln!|print!|eprint!|dbg!|log::|tracing::|unwrap\(|expect\()/;
const SECRET = String.raw`(passphrase|kit|code|join_key)`;
const FORMATTED = new RegExp(String.raw`format!\([^;]*\b${SECRET}\b|\b${SECRET}\s*\.\s*to_string\(`);

/** The structs that derive Debug and have a field holding a secret. */
function debugSecretStructs(source: string): string[] {
  const derived = /#\[derive\(([^)]*)\)\](?:\s*#\[[^\]]*\])*\s*(?:pub(?:\([^)]*\))?\s+)?struct\s+(\w+)\s*\{([^}]*)\}/g;
  const field = new RegExp(String.raw`\b${SECRET}\s*:`);
  return [...source.matchAll(derived)]
    .filter(([, traits, , body]) => /\bDebug\b/.test(traits) && field.test(body))
    .map(([, , name]) => name);
}

test('P9 Rust commands never log, unwrap or Debug a secret', () => {
  const planted = '#[derive(Clone, Debug)]\n#[serde(default)]\npub struct Bad {\n    passphrase: String,\n}';
  assert.deepEqual(debugSecretStructs(planted), ['Bad']);
  for (const file of RUST_FILES) {
    const source = readFileSync(join(ROOT, file), 'utf8');
    assert.doesNotMatch(source, LOGS_OR_PANICS, file);
    assert.doesNotMatch(source, FORMATTED, file);
    assert.deepEqual(debugSecretStructs(source), [], file);
  }
});
