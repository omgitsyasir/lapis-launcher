import { api, toEngineError } from '../api';
import { formatBytes } from '../format';
import { friendly } from '../play-errors';
import { uninstallDoneText } from '../uninstall-plan';
import type { UninstallChoice, UninstallPlan } from '../play-types';
import type { EngineError } from '../types';
import { activity } from './activity.svelte';
import { library } from './library.svelte';
import { saves } from './saves.svelte';
import { toasts } from './toasts.svelte';
import { ui } from './ui.svelte';

/** The uninstall dialog's plan and run. Only the newest plan answer is kept. */
class UninstallStore {
  plan = $state<UninstallPlan | null>(null);
  error = $state<EngineError | null>(null);
  planning = $state(false);
  running = $state(false);
  #turn = 0;

  reset(): void {
    this.#turn += 1;
    this.plan = null;
    this.error = null;
    this.planning = false;
  }

  /** What would go for `choice`; asked again on every change, the latest answer wins. */
  async preview(gameId: string, choice: UninstallChoice): Promise<void> {
    const turn = ++this.#turn;
    this.planning = true;
    this.error = null;
    try {
      const plan = await api.uninstallPlan(gameId, choice);
      if (turn === this.#turn) this.plan = plan;
    } catch (caught) {
      if (turn !== this.#turn) return;
      this.plan = null;
      this.error = toEngineError(caught);
    } finally {
      if (turn === this.#turn) this.planning = false;
    }
  }

  /** `true` when it ran. */
  async run(gameId: string, choice: UninstallChoice): Promise<boolean> {
    if (this.running || library.pending.has(gameId)) return false;
    const title = library.title(gameId);
    this.running = true;
    this.error = null;
    library.pending.set(gameId, 'uninstalling');
    try {
      const report = await api.uninstallGame(gameId, choice);
      const bytes = report.removed.reduce((sum, item) => sum + item.bytes, 0);
      activity.add('info', 'library', `${title}: uninstalled, ${report.removed.length} item(s), ${formatBytes(bytes)}`);
      if (report.safetySaveId) {
        activity.add('info', 'saves', `${title}: saves recorded first as ${report.safetySaveId.slice(0, 8)}`);
      }
      if (report.recordRemoved) {
        activity.add('info', 'library', `${title}: removed from the library`);
        library.remove(gameId);
        saves.drop(gameId);
        ui.go({ kind: 'library', section: 'all' });
      } else {
        await library.refresh(gameId);
        await saves.refresh(gameId);
      }
      toasts.push(uninstallDoneText(title, report), 'info');
      return true;
    } catch (caught) {
      this.error = toEngineError(caught);
      activity.add('error', 'library', `${title}: ${this.error.message} (${this.error.code})`);
      toasts.push(friendly(this.error), 'error');
      await library.refresh(gameId);
      return false;
    } finally {
      library.pending.delete(gameId);
      this.running = false;
    }
  }
}

export const uninstall = new UninstallStore();
