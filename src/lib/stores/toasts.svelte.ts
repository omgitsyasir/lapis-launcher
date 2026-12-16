export type ToastTone = 'info' | 'warn' | 'error';

/** A button on the toast: it runs, then the toast goes. */
export interface ToastAction {
  label: string;
  run: () => void;
}

export interface Toast {
  id: number;
  text: string;
  tone: ToastTone;
  action?: ToastAction;
}

const SHOWN_MS = 6000;
const MAX = 3;

/** Short-lived messages over the window: they vanish after a few seconds or on a click. */
class ToastStore {
  items = $state<Toast[]>([]);
  #next = 1;

  push(text: string, tone: ToastTone = 'info', action?: ToastAction): void {
    const id = this.#next++;
    this.items.push({ id, text, tone, action });
    if (this.items.length > MAX) this.items.splice(0, this.items.length - MAX);
    setTimeout(() => this.dismiss(id), SHOWN_MS);
  }

  dismiss(id: number): void {
    const at = this.items.findIndex((item) => item.id === id);
    if (at >= 0) this.items.splice(at, 1);
  }
}

export const toasts = new ToastStore();
