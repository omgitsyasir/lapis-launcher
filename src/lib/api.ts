import { createMockApi } from './adapter/mock';
import { tauriApi } from './adapter/tauri';
import type { EngineError, LapisApi } from './types';

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

/** True while the data on screen is mock data rather than engine data. */
export const isPreviewData = !isTauri;

const forced =
  typeof window !== 'undefined' ? new URLSearchParams(window.location.search).get('mock') : null;
const mockMode = forced === 'empty' || forced === 'sample' ? forced : 'auto';

// Inside Tauri there is no fallback: an engine that did not open is an error to show.
export const api: LapisApi = isTauri ? tauriApi : createMockApi(mockMode);

/** Engine errors arrive as `{code, message}`; anything else is wrapped to look the same. */
export function toEngineError(error: unknown): EngineError {
  if (typeof error === 'object' && error !== null && 'code' in error && 'message' in error) {
    return error as EngineError;
  }
  const message = error instanceof Error ? error.message : String(error);
  return { code: 'internal', message };
}
