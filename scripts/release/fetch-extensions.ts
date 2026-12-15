// Downloads the pinned official extensions into src-tauri/resources/extensions/<id>.zip.
// Usage: node scripts/release/fetch-extensions.ts [--platform windows|linux] [--pins <file>] [--out <dir>]
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  SUMS_ASSET,
  assetName,
  expectedHash,
  parsePins,
  parseSums,
  platformKey,
  releaseUrl,
  targetPath,
  type Pin,
  type Platform,
} from './bundled-pins.ts';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');

function parseArgs(argv: string[]): { platform: Platform; pins: string; out: string } {
  const opts = new Map<string, string>();
  for (let i = 0; i < argv.length; i += 2) {
    const key = argv[i];
    const value = argv[i + 1];
    if (!['--platform', '--pins', '--out'].includes(key) || value === undefined) {
      throw new Error(`bad argument: ${key}`);
    }
    opts.set(key, value);
  }
  const platform = opts.get('--platform') ?? platformKey(process.platform);
  if (platform !== 'windows' && platform !== 'linux') throw new Error(`bad --platform: ${platform}`);
  return {
    platform,
    pins: resolve(ROOT, opts.get('--pins') ?? 'src-tauri/bundled-extensions.json'),
    out: resolve(ROOT, opts.get('--out') ?? 'src-tauri/resources/extensions'),
  };
}

async function get(url: string): Promise<Buffer> {
  const headers: Record<string, string> = { 'User-Agent': 'lapis-fetch-extensions' };
  const token = process.env.GITHUB_TOKEN;
  if (token && new URL(url).hostname === 'github.com') headers.Authorization = `Bearer ${token}`;
  const res = await fetch(url, { headers, redirect: 'follow' });
  if (!res.ok) throw new Error(`${url} -> HTTP ${res.status}`);
  return Buffer.from(await res.arrayBuffer());
}

const sha256 = (data: Buffer): string => createHash('sha256').update(data).digest('hex');

async function fetchOne(pin: Pin, asset: string, out: string): Promise<string> {
  const sums = parseSums((await get(releaseUrl(pin, SUMS_ASSET))).toString('utf8'));
  const want = expectedHash(sums, asset);
  const target = targetPath(out, pin.id);
  if (existsSync(target) && sha256(readFileSync(target)) === want) return 'up to date';
  const part = `${target}.part`;
  const data = await get(releaseUrl(pin, asset));
  const got = sha256(data);
  if (got !== want) {
    rmSync(part, { force: true });
    throw new Error(`SHA-256 mismatch for ${asset} (expected ${want}, got ${got})`);
  }
  writeFileSync(part, data);
  renameSync(part, target);
  return `downloaded ${(data.length / 1024 / 1024).toFixed(1)} MB`;
}

function removeStale(out: string, pins: Pin[]): void {
  const keep = new Set(pins.map((p) => `${p.id}.zip`));
  for (const name of readdirSync(out)) {
    if (name.endsWith('.zip') && !keep.has(name)) {
      rmSync(join(out, name), { force: true });
      console.log(`removed stale ${name}`);
    }
  }
}

async function main(): Promise<number> {
  const args = parseArgs(process.argv.slice(2));
  const pins = parsePins(JSON.parse(readFileSync(args.pins, 'utf8')));
  const asset = assetName(args.platform);
  mkdirSync(args.out, { recursive: true });
  let failed = 0;
  for (const pin of pins) {
    const label = `${pin.id} @ ${pin.tag}`;
    try {
      console.log(`${label}: ${await fetchOne(pin, asset, args.out)}`);
    } catch (err) {
      failed += 1;
      console.error(`${label}: FAILED ${(err as Error).message}`);
    }
  }
  removeStale(args.out, pins);
  if (failed > 0) console.error(`${failed} of ${pins.length} extension(s) failed`);
  return failed > 0 ? 1 : 0;
}

main().then(
  (code) => process.exit(code),
  (err) => {
    console.error(`error: ${(err as Error).message}`);
    process.exit(1);
  },
);
