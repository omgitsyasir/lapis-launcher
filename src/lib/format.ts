export function formatPlaytime(minutes: number): string {
  if (minutes < 60) return `${minutes}m`;
  return `${Math.floor(minutes / 60)}h ${String(minutes % 60).padStart(2, '0')}m`;
}

export function formatBytes(bytes: number): string {
  if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(1)} GB`;
  if (bytes >= 1e6) return `${(bytes / 1e6).toFixed(1)} MB`;
  return `${Math.round(bytes / 1e3)} KB`;
}

export function formatDate(iso: string): string {
  return new Date(iso).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
}

export const formatClock = (date = new Date()): string => date.toLocaleTimeString('en-GB');

/** A save id without its algorithm prefix, short enough to read. */
export const shortId = (id: string): string => id.slice(id.lastIndexOf(':') + 1).slice(0, 8);

/** The store's 1–9 review score in its own words. */
const REVIEWS = [
  'Overwhelmingly Negative', 'Very Negative', 'Negative', 'Mostly Negative', 'Mixed',
  'Mostly Positive', 'Positive', 'Very Positive', 'Overwhelmingly Positive',
];

export const reviewLabel = (score: number): string | null => REVIEWS[score - 1] ?? null;
