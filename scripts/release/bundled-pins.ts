// Pure logic for the bundled-extensions fetch: pin file validation, URLs and SHA256SUMS parsing.
// No I/O and no network here; scripts/release/fetch-extensions.ts does both.
import { join } from 'node:path';

export interface Pin {
  id: string;
  repo: string;
  tag: string;
}

export type Platform = 'windows' | 'linux';

export const SUMS_ASSET = 'SHA256SUMS';

const ID_RE = /^[a-z0-9][a-z0-9-]*$/;
const REPO_RE = /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/;
const SUM_LINE_RE = /^([0-9a-fA-F]+) [ *](.+)$/;

/** Validates the parsed pin file and returns its pins; throws listing every problem. */
export function parsePins(json: unknown): Pin[] {
  const problems: string[] = [];
  const root = json as { version?: unknown; extensions?: unknown } | null;
  if (root === null || typeof root !== 'object') {
    throw new Error('pin file must be a JSON object');
  }
  if (root.version !== 1) problems.push(`version must be 1, got ${JSON.stringify(root.version)}`);
  const list = root.extensions;
  const pins: Pin[] = [];
  if (!Array.isArray(list) || list.length === 0) {
    problems.push('extensions must be a non-empty array');
  } else {
    const seen = new Set<string>();
    list.forEach((raw, i) => {
      const e = (raw ?? {}) as Record<string, unknown>;
      const where = `extensions[${i}]`;
      const id = typeof e.id === 'string' ? e.id : '';
      const repo = typeof e.repo === 'string' ? e.repo : '';
      const tag = typeof e.tag === 'string' ? e.tag : '';
      if (!ID_RE.test(id)) problems.push(`${where}: bad id ${JSON.stringify(e.id)}`);
      else if (seen.has(id)) problems.push(`${where}: duplicate id ${id}`);
      else seen.add(id);
      if (!REPO_RE.test(repo)) problems.push(`${where}: repo must be owner/name, got ${JSON.stringify(e.repo)}`);
      if (tag.length === 0) problems.push(`${where}: tag is missing`);
      pins.push({ id, repo, tag });
    });
  }
  if (problems.length > 0) throw new Error(`invalid pin file:\n- ${problems.join('\n- ')}`);
  return pins;
}

export function platformKey(nodePlatform: string): Platform {
  if (nodePlatform === 'win32') return 'windows';
  if (nodePlatform === 'linux') return 'linux';
  throw new Error(`unsupported platform: ${nodePlatform}`);
}

export function assetName(platform: Platform): string {
  return `lapis-extension-${platform}.zip`;
}

export function releaseUrl(pin: Pin, asset: string): string {
  return `https://github.com/${pin.repo}/releases/download/${encodeURIComponent(pin.tag)}/${encodeURIComponent(asset)}`;
}

/** Parses `sha256sum` output into file name -> lowercase hex digest. */
export function parseSums(text: string): Map<string, string> {
  const sums = new Map<string, string>();
  for (const raw of text.split('\n')) {
    const line = raw.replace(/\r$/, '');
    if (line.trim() === '') continue;
    const m = SUM_LINE_RE.exec(line);
    if (m === null || m[1].length !== 64) {
      throw new Error(`malformed SHA256SUMS line: ${JSON.stringify(line)}`);
    }
    sums.set(m[2], m[1].toLowerCase());
  }
  return sums;
}

export function expectedHash(sums: Map<string, string>, asset: string): string {
  const hash = sums.get(asset);
  if (hash === undefined) throw new Error(`${asset} is not listed in ${SUMS_ASSET}`);
  return hash;
}

export function targetPath(dir: string, id: string): string {
  return join(dir, `${id}.zip`);
}
