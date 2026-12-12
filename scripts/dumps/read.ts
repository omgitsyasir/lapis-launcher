// Reads dump folders from disk, and keeps asset paths inside them.

import { existsSync } from 'node:fs';
import { readdir, readFile } from 'node:fs/promises';
import { isAbsolute, join, relative, resolve, sep } from 'node:path';
import type { Dump } from './normalize.ts';

/** `segments` under `root`, or `null` if that would leave it. */
export function inside(root: string, ...segments: string[]): string | null {
  const target = resolve(root, ...segments);
  const path = relative(resolve(root), target);
  const leaves = path === '' || path === '..' || path.startsWith(`..${sep}`) || isAbsolute(path);
  return leaves || segments.some((part) => part.includes('\0')) ? null : target;
}

async function json(path: string): Promise<unknown> {
  try {
    return JSON.parse((await readFile(path, 'utf8')).replace(/^﻿/, ''));
  } catch {
    return null;
  }
}

async function assets(folder: string): Promise<Set<string>> {
  const root = join(folder, 'assets');
  if (!existsSync(root)) return new Set();
  const entries = await readdir(root, { recursive: true, withFileTypes: true });
  return new Set(
    entries
      .filter((entry) => entry.isFile())
      .map((entry) => relative(folder, join(entry.parentPath, entry.name)).split(sep).join('/')),
  );
}

export async function readDump(folder: string, appId: number): Promise<Dump> {
  const read = (name: string) => json(join(folder, `${name}.json`));
  const [common, config, depots, ufs, extended, store, achievements, dlc, videos, files] =
    await Promise.all([
      read('02_pics_common'), read('03_pics_config'), read('04_pics_depots'),
      read('05_pics_ufs_saves'), read('06_pics_extended'), read('07_store_appdetails'),
      read('08_achievements_merged'), read('10_dlc_details'), read('11_videos'), assets(folder),
    ]);
  return {
    appId, common, config, depots, ufs, extended, store, achievements, dlc, videos, files,
  };
}

/** The dump folders, `<appid>_<name>`, in the order `index.json` lists them. */
export async function dumpFolders(root: string): Promise<{ appId: number; folder: string }[]> {
  if (!existsSync(root)) return [];
  const found = (await readdir(root, { withFileTypes: true })).flatMap((entry) => {
    const appId = /^(\d+)_/.exec(entry.name)?.[1];
    return entry.isDirectory() && appId ? [{ appId: Number(appId), folder: entry.name }] : [];
  });
  const index = await json(join(root, 'index.json'));
  const order = new Map(
    (Array.isArray(index) ? index : []).map((item: { appId?: unknown }, at) => [
      Number(item?.appId),
      at,
    ]),
  );
  return found.sort((a, b) => (order.get(a.appId) ?? Infinity) - (order.get(b.appId) ?? Infinity));
}
