export type SetupReason = 'add' | 'setup' | 'folderChanged';

/**
 * Which wizard is open: `add` has no game yet (`gameId` stays null until the Add step), the
 * others set up a game already in the library. `open` resolves once the flow ends: `true`
 * when a plan was applied, `false` on skip or cancel. It calls no api itself.
 */
class SetupFlow {
  gameId = $state<string | null>(null);
  reason = $state<SetupReason | null>(null);
  mode = $state<'auto' | 'manual'>('auto');
  #pending: ((applied: boolean) => void) | null = null;

  open(gameId: string | null, reason: SetupReason): Promise<boolean> {
    this.#settle(false);
    this.gameId = gameId;
    this.reason = reason;
    this.mode = 'auto';
    return new Promise((resolve) => {
      this.#pending = resolve;
    });
  }

  /** The add wizard created its game; the manual fallback needs the id. */
  adopt(gameId: string): void {
    this.gameId = gameId;
  }

  manual(): void {
    if (this.gameId) this.mode = 'manual';
  }

  finish(applied: boolean): void {
    this.gameId = null;
    this.reason = null;
    this.mode = 'auto';
    this.#settle(applied);
  }

  #settle(applied: boolean): void {
    const resolve = this.#pending;
    this.#pending = null;
    resolve?.(applied);
  }
}

export const setupFlow = new SetupFlow();
