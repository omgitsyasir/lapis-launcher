// Rewrites the updater manifest of a release to public download URLs and validates it.
// Usage: node scripts/release/fix-latest-json.ts <latest.json> <assets.json> <owner/repo> <tag>
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

export interface Asset {
  id: number;
  name: string;
}

interface Platform {
  url: string;
  signature: string;
}

export interface Manifest {
  version: string;
  platforms: Record<string, Platform>;
  [key: string]: unknown;
}

export interface Options {
  repo: string;
  tag: string;
  assets: Asset[];
}

const REQUIRED = ['windows-x86_64', 'linux-x86_64'];

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

/** The asset file name a manifest URL points at, or null when it is not a known shape. */
function assetName(url: string, assets: Asset[]): string | null {
  const byId = /\/releases\/assets\/(\d+)(?:[/?#].*)?$/.exec(url);
  if (byId) return assets.find((a) => a.id === Number(byId[1]))?.name ?? null;
  const byName = /\/releases\/download\/[^/]+\/([^/?#]+)$/.exec(url);
  return byName ? decodeURIComponent(byName[1]) : null;
}

export function fixManifest(manifest: unknown, opts: Options): Manifest {
  const problems: string[] = [];
  if (!isRecord(manifest) || !isRecord(manifest.platforms)) {
    throw new Error('latest.json has no platforms object.');
  }
  const wanted = opts.tag.replace(/^v/, '');
  if (manifest.version !== wanted) {
    problems.push(`version is ${JSON.stringify(manifest.version)}, expected "${wanted}" (tag ${opts.tag}).`);
  }
  for (const key of REQUIRED) {
    if (!(key in manifest.platforms)) problems.push(`platform ${key} is missing.`);
  }
  const platforms: Record<string, Platform> = {};
  for (const [key, entry] of Object.entries(manifest.platforms)) {
    if (!isRecord(entry)) {
      problems.push(`${key}: entry is not an object.`);
      continue;
    }
    const { url, signature } = entry;
    if (typeof signature !== 'string' || signature.trim() === '') {
      problems.push(`${key}: signature is empty.`);
    }
    const name = typeof url === 'string' ? assetName(url, opts.assets) : null;
    if (name === null || !opts.assets.some((a) => a.name === name)) {
      problems.push(`${key}: url ${JSON.stringify(url)} does not point at an asset of this release.`);
      continue;
    }
    platforms[key] = {
      ...entry,
      url: `https://github.com/${opts.repo}/releases/download/${opts.tag}/${encodeURIComponent(name)}`,
      signature: String(signature),
    };
  }
  if (problems.length > 0) throw new Error(problems.join('\n'));
  return { ...manifest, version: String(manifest.version), platforms };
}

function main(args: string[]): number {
  const [file, assetsFile, repo, tag] = args;
  if (!file || !assetsFile || !repo || !tag) {
    console.error('Usage: fix-latest-json.ts <latest.json> <assets.json> <owner/repo> <tag>');
    return 1;
  }
  try {
    const manifest: unknown = JSON.parse(readFileSync(file, 'utf8'));
    const assets = JSON.parse(readFileSync(assetsFile, 'utf8')) as Asset[];
    const fixed = fixManifest(manifest, { repo, tag, assets });
    writeFileSync(file, JSON.stringify(fixed, null, 2));
    return 0;
  } catch (caught) {
    console.error(`latest.json is not usable:\n${caught instanceof Error ? caught.message : String(caught)}`);
    return 1;
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) process.exit(main(process.argv.slice(2)));
