import { SvelteSet } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import { TRANSFER_STATUS, transferActions } from '../status';
import type { EngineError, TransferJob } from '../types';
import { activity } from './activity.svelte';

const LIMIT = 100;

const isOlder = (job: TransferJob, than: TransferJob) =>
  Date.parse(job.updatedAt) < Date.parse(than.updatedAt);

class TransfersStore {
  jobs = $state<TransferJob[]>([]);
  /** Jobs with a request in flight. */
  busy = new SvelteSet<string>();
  #removed = new Set<string>();
  /** Why the list could not be read, so it is not mistaken for an empty one. */
  error = $state<EngineError | null>(null);

  /** Running or waiting to run: what the rail badge counts. */
  active = $derived(this.jobs.filter((job) => job.state === 'Running' || job.state === 'Queued').length);

  async readAll(): Promise<void> {
    const read = await api.listTransfers(LIMIT).catch((error: unknown) => {
      this.error = toEngineError(error);
      throw error;
    });
    this.error = null;
    this.jobs = read
      .filter((job) => !this.#removed.has(job.id))
      .map((job) => {
        const known = this.jobs.find((item) => item.id === job.id);
        return known && isOlder(job, known) ? known : job;
      });
  }

  /** The job a game could continue with, if it has one. */
  resumableFor(gameId: string): TransferJob | undefined {
    return this.jobs.find((job) => job.gameId === gameId && transferActions(job).resume);
  }

  upsert(job: TransferJob): void {
    const index = this.jobs.findIndex((item) => item.id === job.id);
    const known = this.jobs[index];
    if (known && isOlder(job, known)) return;
    if (known?.state !== job.state) {
      const level = job.state === 'Failed' ? 'error' : 'info';
      const label = TRANSFER_STATUS[job.state].label.toLowerCase();
      const detail = job.error ? `: ${job.error.message}` : '';
      activity.add(level, 'transfers', `${job.title} ${label}${detail}`);
    }
    if (known) this.jobs[index] = job;
    else this.jobs.unshift(job);
  }

  drop(id: string): void {
    this.#removed.add(id);
    this.jobs = this.jobs.filter((job) => job.id !== id);
  }

  async #act(job: TransferJob, work: () => Promise<TransferJob | void>): Promise<void> {
    if (this.busy.has(job.id)) return;
    this.busy.add(job.id);
    try {
      const changed = await work();
      if (changed) this.upsert(changed);
    } catch (error) {
      activity.add('error', 'transfers', `${job.title}: ${toEngineError(error).message}`);
    } finally {
      this.busy.delete(job.id);
    }
  }

  pause = (job: TransferJob) => this.#act(job, () => api.pauseTransfer(job.id));
  resume = (job: TransferJob) => this.#act(job, () => api.resumeTransfer(job.id));
  cancel = (job: TransferJob) => this.#act(job, () => api.cancelTransfer(job.id));
  discard = (job: TransferJob) => this.#act(job, () => api.discardTransfer(job.id));
}

export const transfers = new TransfersStore();
