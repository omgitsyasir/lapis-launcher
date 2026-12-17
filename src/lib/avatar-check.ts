// The checks core makes on an avatar, without decoding pixels: magic bytes, size, header
// dimensions (contract P9-core-02). The launcher checks the same before it sends and before it shows.

export const AVATAR_MAX_BYTES = 262_144;
export const AVATAR_MAX_SIDE = 512;

export type AvatarFormat = 'png' | 'webp';

export interface Sniffed {
  format: AvatarFormat;
  width: number;
  height: number;
}

const PNG_MAGIC = [137, 80, 78, 71, 13, 10, 26, 10];
const ascii = (bytes: Uint8Array, at: number, text: string): boolean =>
  [...text].every((char, i) => bytes[at + i] === char.charCodeAt(0));
const u32be = (b: Uint8Array, at: number): number =>
  ((b[at]! << 24) | (b[at + 1]! << 16) | (b[at + 2]! << 8) | b[at + 3]!) >>> 0;
const u24le = (b: Uint8Array, at: number): number => b[at]! | (b[at + 1]! << 8) | (b[at + 2]! << 16);

function sniffWebp(b: Uint8Array): Sniffed | null {
  if (b.length < 30 || !ascii(b, 0, 'RIFF') || !ascii(b, 8, 'WEBP')) return null;
  if (ascii(b, 12, 'VP8X')) {
    return { format: 'webp', width: u24le(b, 24) + 1, height: u24le(b, 27) + 1 };
  }
  if (ascii(b, 12, 'VP8L')) {
    if (b[20] !== 0x2f) return null;
    const bits = (b[21]! | (b[22]! << 8) | (b[23]! << 16) | (b[24]! << 24)) >>> 0;
    return { format: 'webp', width: (bits & 0x3fff) + 1, height: ((bits >>> 14) & 0x3fff) + 1 };
  }
  if (ascii(b, 12, 'VP8 ')) {
    if (b[23] !== 0x9d || b[24] !== 0x01 || b[25] !== 0x2a) return null;
    return { format: 'webp', width: (b[26]! | (b[27]! << 8)) & 0x3fff, height: (b[28]! | (b[29]! << 8)) & 0x3fff };
  }
  return null;
}

/** The format and size from the headers alone; null when it is neither PNG nor WebP. */
export function sniffAvatar(bytes: Uint8Array): Sniffed | null {
  if (bytes.length >= 24 && PNG_MAGIC.every((value, i) => bytes[i] === value) && ascii(bytes, 12, 'IHDR')) {
    return { format: 'png', width: u32be(bytes, 16), height: u32be(bytes, 20) };
  }
  return sniffWebp(bytes);
}

export type AvatarCheck =
  | { ok: true; format: AvatarFormat; width: number; height: number }
  | { ok: false; reason: 'format' | 'size' | 'dimensions' };

export function checkAvatar(bytes: Uint8Array): AvatarCheck {
  const sniffed = sniffAvatar(bytes);
  if (!sniffed) return { ok: false, reason: 'format' };
  if (bytes.length > AVATAR_MAX_BYTES) return { ok: false, reason: 'size' };
  const { width, height } = sniffed;
  if (width < 1 || height < 1 || width > AVATAR_MAX_SIDE || height > AVATAR_MAX_SIDE) {
    return { ok: false, reason: 'dimensions' };
  }
  return { ok: true, ...sniffed };
}

export const avatarMime = (format: AvatarFormat): string => (format === 'webp' ? 'image/webp' : 'image/png');
