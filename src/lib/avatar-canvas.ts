// Browser only (never imported by tests): turns a picked file into avatar bytes with a canvas.
// The webview is the only decoder of images, here and for received avatars.

import { checkAvatar, type AvatarFormat } from './avatar-check.ts';
import { fitAvatar, type AvatarEncoder, type FittedAvatar } from './avatar-fit.ts';

const MAX_FILE_BYTES = 25 * 1024 * 1024;
const MAX_SOURCE_SIDE = 16_384;

const unreadable = (message = 'That picture could not be read.') => ({ code: 'avatar.unreadable', message });

function canvasEncoder(bitmap: ImageBitmap): AvatarEncoder {
  const crop = Math.min(bitmap.width, bitmap.height);
  const sx = (bitmap.width - crop) / 2;
  const sy = (bitmap.height - crop) / 2;
  return async ({ format, side, quality }) => {
    const canvas = document.createElement('canvas');
    canvas.width = side;
    canvas.height = side;
    const context = canvas.getContext('2d');
    if (!context) return null;
    context.imageSmoothingQuality = 'high';
    context.drawImage(bitmap, sx, sy, crop, crop, 0, 0, side, side);
    const blob = await new Promise<Blob | null>((resolve) =>
      canvas.toBlob(resolve, `image/${format}`, quality),
    );
    if (!blob) return null;
    // What the webview made decides the format, never what was asked.
    const made: AvatarFormat | null = blob.type === 'image/webp' ? 'webp' : blob.type === 'image/png' ? 'png' : null;
    return made ? { bytes: new Uint8Array(await blob.arrayBuffer()), format: made } : null;
  };
}

export async function encodeAvatarFile(file: File): Promise<FittedAvatar> {
  if (!file.type.startsWith('image/')) throw unreadable(`${file.name || 'That file'} is not an image.`);
  if (file.size > MAX_FILE_BYTES) throw unreadable('That picture is larger than 25 MiB.');
  let bitmap: ImageBitmap;
  try {
    bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' });
  } catch {
    throw unreadable();
  }
  try {
    if (bitmap.width > MAX_SOURCE_SIDE || bitmap.height > MAX_SOURCE_SIDE) {
      throw unreadable('That picture is too large to read.');
    }
    const fitted = await fitAvatar(bitmap, canvasEncoder(bitmap));
    if (!checkAvatar(fitted.bytes).ok) throw unreadable();
    return fitted;
  } finally {
    bitmap.close();
  }
}
