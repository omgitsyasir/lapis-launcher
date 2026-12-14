export type SetupReason = 'added' | 'setup' | 'folderChanged';

/**
 * Which game is being set up, and in which form. `open` resolves once the flow ends: `true`
 * when a plan was applied, `false` on skip or cancel. It calls no api itself.
 */
class SetupFlow {
  gameId = $state<string | null>(null);
  reason = $state<SetupReason | null>(null);
  mode = $state<'auto' | 'manual'>('auto');
  #pending: ((applied: boolean) => void) | null = null;

  open(gameId: string, reason: SetupReason): Promise<boolean> {
    this.#settle(false);
    this.gameId = gameId;
    this.reason = reason;
    this.mode = 'auto';
    return new Promise((resolve) => {
      this.#pending = resolve;
    });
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
