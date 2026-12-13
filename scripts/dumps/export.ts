// Exports the dumps as one folder per game, `<out_dir>/steam_<appid>/details.json` plus its
// assets: `pnpm dumps:export <out_dir>`. Feed each folder to `seed_demo --details`.

import { copyFile, mkdir, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { mapAssets } from '../../src/lib/media-types.ts';
import { normalize } from './normalize.ts';
import { dumpFolders, inside, readDump } from './read.ts';

const dumps = resolve(import.meta.dirname, '../../mock_dumps');

async function main(outDir: string): Promise<void> {
  const folders = await dumpFolders(dumps);
  if (!folders.length) throw new Error(`no dumps in ${dumps}`);
  for (const { appId, folder } of folders) {
    const source = join(dumps, folder);
    const details = normalize(await readDump(source, appId));
    const target = join(outDir, `steam_${appId}`);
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
    await writeFile(join(target, 'details.json'), JSON.stringify(details, null, 2));
    console.log(`steam:${appId}  ${assets.size} files`);
  }
}

const outDir = process.argv.slice(2).find((arg) => arg !== '--');
if (!outDir) {
  console.error('usage: pnpm dumps:export <out_dir>');
  console.error('then: cargo run --example seed_demo -- <data_dir> <source_dir> steam:<appid> <title> --details <out_dir>/steam_<appid>');
  process.exit(1);
}
await main(resolve(outDir));
