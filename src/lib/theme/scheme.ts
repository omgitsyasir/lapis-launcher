// Light, Dark or System: which scheme is showing, and which theme each scheme remembers. Pure,
// apart from the matchMedia listener.

import { presetById, type Preset, type PresetId, type Scheme } from './presets.ts';

export type SchemeChoice = Scheme | 'system';

export const SCHEME_CHOICES: readonly SchemeChoice[] = ['light', 'dark', 'system'];

/** What the theme picker needs: the choice and the theme each scheme remembers. */
export interface SchemeMemory {
  scheme: SchemeChoice;
  darkPreset: PresetId;
  lightPreset: PresetId;
}

/** The scheme on screen: the choice itself, or the computer's when the choice is System. */
export function resolveScheme(choice: SchemeChoice, systemPrefersDark: boolean): Scheme {
  if (choice === 'system') return systemPrefersDark ? 'dark' : 'light';
  return choice;
}

export function presetFor(memory: SchemeMemory, systemPrefersDark: boolean): Preset {
  const scheme = resolveScheme(memory.scheme, systemPrefersDark);
  return presetById(scheme === 'dark' ? memory.darkPreset : memory.lightPreset);
}

/** Remember `id` for the scheme it belongs to. */
export function withPreset(memory: SchemeMemory, id: PresetId): SchemeMemory {
  return presetById(id).scheme === 'dark' ? { ...memory, darkPreset: id } : { ...memory, lightPreset: id };
}

const QUERY = '(prefers-color-scheme: dark)';

export function systemPrefersDark(): boolean {
  return typeof matchMedia === 'function' ? matchMedia(QUERY).matches : true;
}

/** Calls `onChange` when the computer's scheme flips. Returns the unsubscribe function. */
export function watchSystemScheme(onChange: (prefersDark: boolean) => void): () => void {
  if (typeof matchMedia !== 'function') return () => {};
  const query = matchMedia(QUERY);
  const handler = (event: MediaQueryListEvent) => onChange(event.matches);
  query.addEventListener('change', handler);
  return () => query.removeEventListener('change', handler);
}
