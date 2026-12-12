import { connect } from '../api';
import type { Game, GameState, LogLine, PlaytimeStats, SaveSnapshot, Transfer } from '../types';

/** What the mock Play/Install button does from each state; queued waits. */
const NEXT_STATE: Partial<Record<GameState, { state: GameState; log: string }>> = {
  installed: { state: 'running', log: 'Started' },
  running: { state: 'installed', log: 'Stopped' },
  not_installed: { state: 'installed', log: 'Installed' },
  failed: { state: 'installed', log: 'Repaired' },
};

class LibraryStore {
  games = $state<Game[]>([]);
  transfers = $state<Transfer[]>([]);
  saves = $state<SaveSnapshot[]>([]);
  logs = $state<LogLine[]>([]);
  stats = $state<PlaytimeStats>({ days: [], totalMinutes: 0 });
  isPreviewData = $state(false);
  loaded = $state(false);
  error = $state<string | null>(null);

  running = $derived(this.games.find((game) => game.state === 'running'));
  installedCount = $derived(
    this.games.filter((game) => game.state === 'installed' || game.state === 'running').length,
  );
  activeTransfers = $derived(this.transfers.filter((item) => item.state === 'active').length);

  async load(): Promise<void> {
    try {
      const { api, isPreviewData } = await connect();
      [this.games, this.transfers, this.saves, this.logs, this.stats] = await Promise.all([
        api.listGames(),
        api.listTransfers(),
        api.listSaves(),
        api.listLogs(),
        api.getPlaytimeStats(),
      ]);
      this.isPreviewData = isPreviewData;
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error);
    }
    this.loaded = true;
  }

  find(id: string): Game | undefined {
    return this.games.find((game) => game.id === id);
  }

  toggle(id: string): void {
    const game = this.find(id);
    const next = game && NEXT_STATE[game.state];
    if (!game || !next) return;
    game.state = next.state;
    if (next.state === 'running') game.lastPlayed = new Date().toISOString();
    this.logs.push({
      id: this.logs.reduce((max, line) => Math.max(max, line.id), 0) + 1,
      at: new Date().toLocaleTimeString('en-GB'),
      level: 'info',
      source: 'launch',
      message: `${next.log} ${game.title}`,
    });
  }
}

export const library = new LibraryStore();
