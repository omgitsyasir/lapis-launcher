// Writes live-mode sidecars from the dumps: `pnpm dumps:export <data_dir>`.

import { copyFile, mkdir, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { mapAssets } from '../../src/lib/media-types.ts';
import { normalize } from './normalize.ts';
import { dumpFolders, inside, readDump } from './read.ts';

const dumps = resolve(import.meta.dirname, '../../mock_dumps');

async function main(dataDir: string): Promise<void> {
  const folders = await dumpFolders(dumps);
  if (!folders.length) throw new Error(`no dumps in ${dumps}`);
  for (const { appId, folder } of folders) {
    const source = join(dumps, folder);
    const details = normalize(await readDump(source, appId));
    const target = join(dataDir, 'media', `steam_${appId}`);
    const assets = new Set<string>();
    mapAssets(details, (path) => (assets.add(path), path));
    for (const asset of assets) {
      const from = inside(source, asset);
      const to = inside(target, asset);
      if (!from || !to) continue;
      await mkdir(dirname(to), { recursive: true });
      await copyFile(from, to);
    }
    await mkdir(target, { recursive: true });
    await writeFile(join(target, 'media.json'), JSON.stringify(details, null, 2));
    console.log(`steam:${appId}  ${assets.size} files`);
  }
}

const dataDir = process.argv.slice(2).find((arg) => arg !== '--');
if (!dataDir) {
  console.error('usage: pnpm dumps:export <data_dir>');
  process.exit(1);
}
await main(resolve(dataDir));
