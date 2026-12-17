// The profile accent swatches. Colour literals live here (styles only); everything else reads
// them from this list, so a profile accent is always one of these or nothing.

export const ACCENT_SWATCHES: readonly { id: string; label: string; hex: string }[] = [
  { id: 'lapis', label: 'Lapis', hex: '#3f6fd8' },
  { id: 'teal', label: 'Teal', hex: '#1fa89a' },
  { id: 'green', label: 'Green', hex: '#4caf50' },
  { id: 'amber', label: 'Amber', hex: '#e0a21a' },
  { id: 'orange', label: 'Orange', hex: '#e8702a' },
  { id: 'rose', label: 'Rose', hex: '#d9486f' },
  { id: 'violet', label: 'Violet', hex: '#8a5cd6' },
  { id: 'slate', label: 'Slate', hex: '#6b7a90' },
];

const ACCENT = /^#[0-9a-f]{6}$/;

/** Core's shape of an accent: `#rrggbb`, lower-case. */
export const isAccent = (value: unknown): value is string => typeof value === 'string' && ACCENT.test(value);

export const swatchLabel = (hex: string | null | undefined): string =>
  ACCENT_SWATCHES.find((swatch) => swatch.hex === hex)?.label ?? 'None';
