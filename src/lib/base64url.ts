// base64url (RFC 4648 section 5) without padding: the form core uses for a recovery kit's bytes.
// The errors never echo the input, which may be a kit.

const ALPHABET = /^[A-Za-z0-9_-]*$/;

export function encode(bytes: number[] | Uint8Array): string {
  let binary = '';
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

export function decode(text: string): number[] {
  if (!ALPHABET.test(text) || text.length % 4 === 1) throw new Error('Not a base64url string.');
  const binary = atob(text.replace(/-/g, '+').replace(/_/g, '/'));
  return Array.from(binary, (char) => char.charCodeAt(0));
}
