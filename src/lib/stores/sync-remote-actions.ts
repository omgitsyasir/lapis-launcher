// What the page does to one remote through the sidecar (`remoteCall`): sign in, test, unlock,
// lock. The store hands itself in, so errors and pending flags stay where the store keeps them.

import { api } from '../api';
import type { RemoteDto } from '../sync-types';
import type { EngineError } from '../types';
import { toasts } from './toasts.svelte';

export interface RemoteHost {
  act(key: string, errorKey: string, work: () => Promise<unknown>): Promise<EngineError | null>;
  readRemotes(): Promise<void>;
  /** Remote ids waiting for the browser sign-in. */
  signingIn: Record<string, true>;
}

/** `unlock {passphrase, create}`: `create` is true while the remote waits for its first passphrase. */
export const unlockRemote = (host: RemoteHost, remote: RemoteDto, passphrase: string) =>
  host.act(`unlock:${remote.remoteId}`, `unlock:${remote.remoteId}`, async () => {
    await api.remoteCall(remote.extensionId, remote.remoteId, 'unlock', {
      passphrase,
      create: remote.status.action === 'create',
    });
    await host.readRemotes();
  });

export const lockRemote = (host: RemoteHost, remote: RemoteDto) =>
  host.act(`lock:${remote.remoteId}`, `remote:${remote.remoteId}`, async () => {
    await api.remoteCall(remote.extensionId, remote.remoteId, 'lock');
    await host.readRemotes();
  });

/** The result is a toast; an error also stays on the remote's row. */
export async function testRemote(host: RemoteHost, remote: RemoteDto): Promise<void> {
  let result: unknown = null;
  const error = await host.act(`test:${remote.remoteId}`, `remote:${remote.remoteId}`, async () => {
    result = await api.remoteCall(remote.extensionId, remote.remoteId, 'test');
  });
  if (error) return void toasts.push(`${remote.name}: ${error.message}`, 'error');
  const ok = (result as { ok?: boolean } | null)?.ok === true;
  toasts.push(ok ? `${remote.name} works.` : `${remote.name} did not answer.`, ok ? 'info' : 'warn');
}

/** Asks the extension for the sign-in address and opens it in the system browser; the engine
 *  reports the result with `remotesChanged`. */
export async function signInRemote(host: RemoteHost, remote: RemoteDto): Promise<EngineError | null> {
  const error = await host.act(`signin:${remote.remoteId}`, `remote:${remote.remoteId}`, async () => {
    const answer = await api.remoteCall(remote.extensionId, remote.remoteId, 'authorize');
    const url = (answer as { authUrl?: unknown } | null)?.authUrl;
    if (typeof url === 'string') await api.openExternalUrl(url);
  });
  if (error) return error;
  host.signingIn[remote.remoteId] = true;
  return null;
}
