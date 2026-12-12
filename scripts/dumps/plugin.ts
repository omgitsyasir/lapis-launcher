// Serve-only: hands `mock_dumps/` to the preview. A build never sees it.

import { createReadStream } from 'node:fs';
import { stat } from 'node:fs/promises';
import type { ServerResponse } from 'node:http';
import { extname, join } from 'node:path';
import type { Plugin } from 'vite';
import { normalize, titleOf } from './normalize.ts';
import { dumpFolders, inside, readDump } from './read.ts';

const TYPES: Record<string, string> = {
  '.jpg': 'image/jpeg',
  '.png': 'image/png',
  '.ico': 'image/x-icon',
  '.mp4': 'video/mp4',
  '.webm': 'video/webm',
};

function send(response: ServerResponse, body: unknown): void {
  response.setHeader('Content-Type', 'application/json; charset=utf-8');
  response.setHeader('Cache-Control', 'no-store');
  response.end(JSON.stringify(body));
}

function refuse(response: ServerResponse, status: number): void {
  response.statusCode = status;
  response.end();
}

/** `path` is what follows `/__dumps/`, already decoded segment by segment. */
async function answer(root: string, path: string[], response: ServerResponse): Promise<void> {
  const [kind, name, ...rest] = path;
  const folders = await dumpFolders(root);

  if (kind === 'index.json') {
    const games = await Promise.all(
      folders.map(async ({ appId, folder }) => {
        const dump = await readDump(join(root, folder), appId);
        return { appId, folder, title: titleOf(dump), details: normalize(dump) };
      }),
    );
    return send(response, games);
  }
  const found = folders.find((item) => item.folder === name);
  if (!found) return refuse(response, 404);
  const folder = join(root, found.folder);
  if (kind === 'details') {
    return send(response, normalize(await readDump(folder, found.appId)));
  }
  const file = kind === 'files' && rest[0] === 'assets' ? inside(folder, ...rest) : null;
  const type = file ? TYPES[extname(file).toLowerCase()] : undefined;
  if (!file || !type || !(await stat(file).catch(() => null))?.isFile()) {
    return refuse(response, 404);
  }
  response.setHeader('Content-Type', type);
  createReadStream(file)
    .on('error', () => response.destroy())
    .pipe(response);
}

export function dumpsPlugin(root: string): Plugin {
  return {
    name: 'lapis-mock-dumps',
    apply: 'serve',
    configureServer(server) {
      server.middlewares.use('/__dumps', (request, response) => {
        let path: string[];
        try {
          const url = (request.url ?? '').split('?')[0] ?? '';
          path = url.split('/').filter(Boolean).map(decodeURIComponent);
        } catch {
          return refuse(response, 400);
        }
        const unsafe = (part: string) => part === '..' || /[\\/\0]/.test(part);
        if (path.some(unsafe)) return refuse(response, 403);
        answer(root, path, response).catch((error: unknown) => {
          server.config.logger.error(`mock dumps: ${String(error)}`);
          refuse(response, 500);
        });
      });
    },
  };
}
