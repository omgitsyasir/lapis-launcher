import type { Seed } from './presets';

const SIZE = 48;
const BUCKETS = 24;
/** Share of pixels that must be colorful before artwork is allowed to tint. */
const MIN_VIVID = 0.04;
const cache = new Map<string, Promise<Seed | null>>();

function toLinear(channel: number): number {
  const v = channel / 255;
  return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
}

function toOklch(r: number, g: number, b: number): { l: number; c: number; h: number } {
  const lr = toLinear(r);
  const lg = toLinear(g);
  const lb = toLinear(b);
  const l = Math.cbrt(0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb);
  const m = Math.cbrt(0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb);
  const s = Math.cbrt(0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb);
  const a = 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s;
  const bb = 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s;
  return {
    l: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    c: Math.hypot(a, bb),
    h: (Math.atan2(bb, a) * 180) / Math.PI,
  };
}

/** Chroma-weighted dominant hue of RGBA pixel data, or null for greyscale art. */
export function dominantSeed(data: Uint8ClampedArray): Seed | null {
  const buckets = Array.from({ length: BUCKETS }, () => ({ weight: 0, x: 0, y: 0, c2: 0 }));
  let vivid = 0;
  for (let i = 0; i < data.length; i += 4) {
    if ((data[i + 3] ?? 0) < 128) continue;
    const { l, c, h } = toOklch(data[i] ?? 0, data[i + 1] ?? 0, data[i + 2] ?? 0);
    if (l < 0.2 || l > 0.95 || c < 0.045) continue;
    vivid += 1;
    const hue = (h + 360) % 360;
    const bucket = buckets[Math.floor(hue / (360 / BUCKETS)) % BUCKETS]!;
    bucket.weight += c;
    bucket.x += Math.cos((hue * Math.PI) / 180) * c;
    bucket.y += Math.sin((hue * Math.PI) / 180) * c;
    bucket.c2 += c * c;
  }
  if (vivid < (data.length / 4) * MIN_VIVID) return null;
  const best = buckets.reduce((a, b) => (b.weight > a.weight ? b : a));
  const hue = (Math.atan2(best.y, best.x) * 180) / Math.PI;
  return {
    h: Math.round((hue + 360) % 360),
    c: Math.round(Math.min(0.18, best.c2 / best.weight) * 1000) / 1000,
  };
}

function read(url: string): Promise<Seed | null> {
  return new Promise((resolve) => {
    const image = new Image();
    image.onload = () => {
      try {
        const canvas = document.createElement('canvas');
        canvas.width = SIZE;
        canvas.height = SIZE;
        const context = canvas.getContext('2d', { willReadFrequently: true });
        if (!context) return resolve(null);
        context.drawImage(image, 0, 0, SIZE, SIZE);
        resolve(dominantSeed(context.getImageData(0, 0, SIZE, SIZE).data));
      } catch {
        resolve(null);
      }
    };
    image.onerror = () => resolve(null);
    // Without this the canvas is tainted by asset-protocol images and cannot be read.
    if (!url.startsWith('data:')) image.crossOrigin = 'anonymous';
    image.src = url;
  });
}

/** Cached by URL; never rejects. */
export function extractSeed(url: string): Promise<Seed | null> {
  let result = cache.get(url);
  if (!result) {
    result = read(url);
    cache.set(url, result);
  }
  return result;
}
