// Title-free generated cover art for the mock catalogue. Colour literals live here (styles only).

function hue(seed: number, shift: number): number {
  return (seed + shift) % 360;
}

/** A 300x400 abstract cover as a data: URI; same seed gives the same art. */
export function generatedCover(seed: number): string {
  const h = seed % 360;
  const h2 = hue(h, 40 + (seed % 5) * 20);
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="300" height="400" viewBox="0 0 300 400">` +
    `<rect width="300" height="400" fill="hsl(${h} 60% 22%)"/>` +
    `<circle cx="${80 + (seed % 140)}" cy="${110 + (seed % 60)}" r="${70 + (seed % 40)}" fill="hsl(${h2} 65% 52%)"/>` +
    `<path d="M0 320 90 200l70 90 60-70 80 100v160H0Z" fill="hsl(${h} 60% 38%)"/>` +
    `<path d="M0 370l110-60 80 50 110-60v100H0Z" fill="hsl(${h2} 55% 16%)"/>` +
    `</svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}
