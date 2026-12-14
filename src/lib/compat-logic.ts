// Pure rules behind the compatibility card.

import type { CompatProbe, ProcessorStatus } from './compat-types';

export type Verdict = 'unknown' | 'blocked' | 'limited' | 'good';

export function compatVerdict(probe: CompatProbe | null): Verdict {
  if (!probe) return 'unknown';
  if (probe.antiCheat.length) return 'blocked';
  if (probe.launchers.length || probe.steamworks === null || !probe.willUseEmu) return 'limited';
  return 'good';
}

const VERDICTS: Record<Verdict, string> = {
  unknown: 'Not checked yet',
  blocked: 'Blocked',
  limited: 'Limited',
  good: 'Good',
};

export const verdictLabel = (verdict: Verdict): string => VERDICTS[verdict];

export interface FeatureRow {
  label: 'Achievements' | 'Cloud/Saves' | 'Rich Presence' | 'Multiplayer';
  /** `null` when it is not known. */
  ok: boolean | null;
}

export function featureRows(probe: CompatProbe | null): FeatureRow[] {
  const features = probe?.steamworks?.features ?? null;
  return [
    { label: 'Achievements', ok: features ? features.achievements : null },
    { label: 'Cloud/Saves', ok: features ? features.cloud : null },
    { label: 'Rich Presence', ok: features ? features.richPresence : null },
    { label: 'Multiplayer', ok: features ? features.multiplayer : null },
  ];
}

const PROCESSOR: Record<ProcessorStatus, string> = {
  applied: 'Applied',
  notNeeded: 'Not needed',
  failed: 'Failed',
  off: 'Off',
  pending: 'Pending',
};

export const processorLabel = (status: ProcessorStatus | null): string =>
  status ? PROCESSOR[status] : 'Unknown';
