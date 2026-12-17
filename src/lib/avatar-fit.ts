// Fits a picked image into the avatar limits. The encoder is injected: the browser's canvas
// in the app (avatar-canvas.ts), a fake in tests.

import { AVATAR_MAX_SIDE, checkAvatar, type AvatarFormat } from './avatar-check.ts';

export interface EncodeJob {
  format: AvatarFormat;
  side: number;
  quality: number;
}

export type AvatarEncoder = (job: EncodeJob) => Promise<{ bytes: Uint8Array; format: AvatarFormat } | null>;

export interface FittedAvatar {
  bytes: Uint8Array;
  format: AvatarFormat;
  side: number;
}

const QUALITIES = [0.92, 0.82, 0.72, 0.62, 0.5, 0.4, 0.3];
const SIDES = [512, 384, 256, 192, 128, 96, 64];
const STEPPED_QUALITY = 0.5;

const fits = (bytes: Uint8Array, format: AvatarFormat): boolean => {
  const checked = checkAvatar(bytes);
  return checked.ok && checked.format === format;
};

/** A centre-cropped square, WebP first and PNG when the webview cannot encode WebP. */
export async function fitAvatar(
  source: { width: number; height: number },
  encode: AvatarEncoder,
): Promise<FittedAvatar> {
  const full = Math.min(AVATAR_MAX_SIDE, source.width, source.height);
  const sides = [full, ...SIDES.filter((side) => side < full)];
  let answered = false;

  for (const [index, side] of sides.entries()) {
    // WebP: full side across all qualities, then the smaller sides at one quality.
    const qualities = index === 0 ? QUALITIES : [STEPPED_QUALITY];
    for (const quality of qualities) {
      const result = await encode({ format: 'webp', side, quality });
      if (result) answered = true;
      if (!result || result.format !== 'webp') return fitPng(sides, encode, side, answered);
      if (fits(result.bytes, 'webp')) return { bytes: result.bytes, format: 'webp', side };
    }
  }
  throw tooLarge();
}

async function fitPng(
  sides: number[],
  encode: AvatarEncoder,
  from: number,
  answeredBefore: boolean,
): Promise<FittedAvatar> {
  let answered = answeredBefore;
  for (const side of sides.filter((value) => value <= from)) {
    const result = await encode({ format: 'png', side, quality: 1 });
    if (!result) continue;
    answered = true;
    if (result.format === 'png' && fits(result.bytes, 'png')) return { bytes: result.bytes, format: 'png', side };
  }
  throw answered ? tooLarge() : unreadable();
}

const tooLarge = () => ({ code: 'avatar.tooLarge', message: 'That picture is still too large after shrinking it.' });
const unreadable = () => ({ code: 'avatar.unreadable', message: 'That picture could not be read.' });
