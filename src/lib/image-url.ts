// Which image URLs the window may load, and how. Pure: no Svelte or Tauri.

// Only images the window can load as they are: inline, same origin, or the asset protocol.
const ASSET = /^(asset:\/\/|https?:\/\/asset\.localhost\/)/;
const sameOrigin = (url: string) => url.startsWith('/') && !url.startsWith('//');

export const loadable = (url: string | null): url is string =>
  url !== null && (url.startsWith('data:') || sameOrigin(url) || ASSET.test(url));

function isHttps(url: string): boolean {
  try {
    return new URL(url).protocol === 'https:';
  } catch {
    return false;
  }
}

/** `loadable`, plus absolute https URLs: for an image the player set themselves. */
export const userLoadable = (url: string | null): url is string =>
  loadable(url) || (url !== null && isHttps(url));

/** `crossorigin` for an img: only local sources send CORS headers; remote CDNs often do not. */
export function corsMode(url: string): 'anonymous' | undefined {
  return ASSET.test(url) || sameOrigin(url) ? 'anonymous' : undefined;
}
