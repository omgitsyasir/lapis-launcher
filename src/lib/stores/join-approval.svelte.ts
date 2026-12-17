import { api, toEngineError } from '../api';
import { approveFailure, isExpired, openRequests, requesterLabel } from '../join-approval';
import type { JoinRequestSummary } from '../user-identity-types';
import { toasts } from './toasts.svelte';

export const JOIN_NOTICE_TEXT = 'A device wants to join as you';

/** A device that asks to join this ready identity: a notice and a toast, then a dialog the user opens. */
class JoinApprovalStore {
  requests = $state<JoinRequestSummary[]>([]);
  /** The request whose dialog is open. */
  target = $state<string | null>(null);
  /** The clock the dialog and notice read; ticked by the dialog while it is open. */
  now = $state(Date.now());

  open = $derived(openRequests(this.requests, this.now));
  current = $derived(this.requests.find((request) => request.requestId === this.target) ?? null);

  /** Reads the engine's open requests (on start and when the identity changes). */
  async refresh(): Promise<void> {
    try {
      this.requests = await api.joinRequests();
    } catch {
      this.requests = [];
    }
    this.now = Date.now();
    if (this.target && !this.current) this.target = null;
  }

  /** The `joinRequested` event: the notice and one toast; never a dialog. */
  async requested(event: { requestId: string; name: string }): Promise<void> {
    const known = this.requests.some((request) => request.requestId === event.requestId);
    await this.refresh();
    if (known || !this.requests.some((request) => request.requestId === event.requestId)) return;
    toasts.push(JOIN_NOTICE_TEXT, 'info', {
      label: 'Review',
      run: () => this.review(event.requestId),
    });
  }

  review(requestId: string): void {
    this.now = Date.now();
    this.target = requestId;
  }

  closeDialog(): void {
    this.target = null;
  }

  tick(): void {
    this.now = Date.now();
    if (this.current && isExpired(this.current, this.now)) this.finish('This request expired.');
    const live = this.requests.filter((request) => !isExpired(request, this.now));
    if (live.length !== this.requests.length) this.requests = live;
  }

  /** Approves with the typed code; resolves to the problem to show, or null when approved. */
  async approve(code: string): Promise<{ message: string; ends: boolean } | null> {
    const request = this.current;
    if (!request) return null;
    try {
      await api.approveJoin(request.requestId, code);
    } catch (caught) {
      const failure = approveFailure(toEngineError(caught), request.name);
      if (failure.ends) this.finish(failure.message);
      return failure;
    }
    this.drop(request.requestId);
    toasts.push(`${requesterLabel(request)} can now use your identity.`, 'info');
    return null;
  }

  /** "Not me". */
  async reject(): Promise<void> {
    const request = this.current;
    if (!request) return;
    this.drop(request.requestId);
    await api.rejectJoin(request.requestId).catch(() => undefined);
  }

  /** The request is over: it leaves the notice, the dialog closes, and a toast says why. */
  finish(message: string): void {
    if (this.target) this.drop(this.target);
    toasts.push(message, 'warn');
  }

  drop(requestId: string): void {
    this.requests = this.requests.filter((request) => request.requestId !== requestId);
    if (this.target === requestId) this.target = null;
  }
}

export const joinApproval = new JoinApprovalStore();
