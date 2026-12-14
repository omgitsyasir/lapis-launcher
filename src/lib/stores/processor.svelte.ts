import { SvelteSet } from 'svelte/reactivity';
import { api, toEngineError } from '../api';
import { checkToolList } from '../processor-logic';
import type { GameProcessorConfig, ProcessorSettings, ProcessorTool } from '../processor-types';
import type { EngineError } from '../types';
import { library } from './library.svelte';
import { toasts } from './toasts.svelte';
import { ui } from './ui.svelte';

/** The executable-processor tools, and what each game's processor is doing now. */
class ProcessorStore {
  settings = $state<ProcessorSettings | null>(null);
  /** The engine's last complaint about the tool list; shown in the Settings form. */
  error = $state<EngineError | null>(null);
  busy = $state(false);
  /** Games whose tool is running right now. */
  running = new SvelteSet<string>();
  /** Games with a call in flight. */
  pending = new SvelteSet<string>();
  /** Set when something asks for the Executable Processor section; Settings clears it. */
  wanted = $state(false);

  /** Opens Settings on the Executable Processor section. */
  show(): void {
    this.wanted = true;
    ui.settingsOpen = true;
  }

  async load(): Promise<void> {
    try {
      this.settings = await api.processorSettings();
    } catch (caught) {
      this.error = toEngineError(caught);
    }
  }

  /** Saves the whole list; `true` when the engine took it. */
  async saveTools(tools: ProcessorTool[]): Promise<boolean> {
    const plain = $state.snapshot(tools);
    const problem = checkToolList(plain);
    if (problem) {
      this.error = { code: 'processor.invalidTool', message: problem };
      return false;
    }
    this.busy = true;
    this.error = null;
    try {
      await api.setProcessorSettings({ tools: plain });
      await this.load();
      return true;
    } catch (caught) {
      this.error = toEngineError(caught);
      return false;
    } finally {
      this.busy = false;
    }
  }

  async setGame(gameId: string, config: GameProcessorConfig): Promise<void> {
    await this.#call(gameId, () => api.setGameProcessor(gameId, $state.snapshot(config)));
  }

  async rerun(gameId: string): Promise<void> {
    await this.#call(gameId, async () => {
      const record = await api.rerunProcessor(gameId);
      toasts.push(`Processor ran: ${record.status === 'notNeeded' ? 'not needed' : record.status}`);
    });
  }

  async clear(gameId: string): Promise<void> {
    await this.#call(gameId, async () => {
      await api.clearProcessorCache(gameId);
      toasts.push('Processor cache cleared');
    });
  }

  started(gameId: string): void {
    this.running.add(gameId);
  }

  finished(gameId: string): void {
    this.running.delete(gameId);
  }

  async #call(gameId: string, work: () => Promise<unknown>): Promise<void> {
    this.pending.add(gameId);
    try {
      await work();
    } catch (caught) {
      toasts.push(toEngineError(caught).message, 'error');
    } finally {
      this.pending.delete(gameId);
      this.running.delete(gameId);
      void library.refresh(gameId);
    }
  }
}

export const processor = new ProcessorStore();
