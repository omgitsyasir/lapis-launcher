import { tick } from 'svelte';

const KEY = 'data-focus-key';

/**
 * For an inline form: moves focus to its first field on open, and on close returns it to the
 * element that opened it (found again by its `data-focus-key`, since it may have been re-rendered).
 */
export function focusScope(node: HTMLElement): { destroy(): void } {
  const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  const key = opener?.getAttribute(KEY) ?? null;
  node.querySelector<HTMLElement>('input, select, textarea')?.focus();
  return {
    destroy() {
      void tick().then(() => {
        const target = key ? document.querySelector<HTMLElement>(`[${KEY}="${key}"]`) : opener;
        if (target?.isConnected) target.focus();
      });
    },
  };
}
