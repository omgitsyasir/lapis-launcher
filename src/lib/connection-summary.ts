// The "why friends can or cannot reach you" text on Settings > Connection. Pure: it only reads what
// the daemon reports, so it is a best guess and says so (BEST_GUESS goes under the details).

import type { ConnectionStatus } from './connection-types';

export type ReachabilityLevel = 'off' | 'good' | 'limited' | 'none';

export interface ReachabilitySummary {
  level: ReachabilityLevel;
  headline: string;
  reasons: string[];
  tips: string[];
}

export const BEST_GUESS =
  'Lapis cannot see your router type, so this is a best guess from what the daemon reports.';

const MAX_TIPS = 3;

/** The port of the first listen address, e.g. `quic://0.0.0.0:31337` -> 31337. */
export function firstListenPort(listen: string[]): string | null {
  for (const address of listen) {
    const found = /:(\d{1,5})(?:[/?].*)?$/.exec(address);
    if (found) return found[1];
  }
  return null;
}

function portOf(address: string): string {
  return /:(\d{1,5})$/.exec(address)?.[1] ?? address;
}

function methodName(method: string): string {
  return method === 'upnp' ? 'UPnP' : method === 'natpmp' ? 'NAT-PMP' : method;
}

/**
 * `helping` is what the saved settings apply; `stunCount` is the saved STUN list length.
 * Both come from settings, since the status does not carry the list.
 */
export function summarizeReachability(
  status: ConnectionStatus,
  helping: { devices: boolean; friends: boolean },
  stunCount: number,
): ReachabilitySummary {
  if (!status.running) return { level: 'off', headline: 'Peer-to-peer is off', reasons: [], tips: [] };

  const mapped = status.natMappings.filter((item) => item.method === 'upnp' || item.method === 'natpmp');
  const v6 = status.ipv6.state === 'listening';
  const direct = mapped.length > 0 || v6;
  const port = firstListenPort(status.listen);

  let level: ReachabilityLevel;
  let headline: string;
  const reasons: string[] = [];
  if (direct) {
    level = 'good';
    headline = 'Friends can connect straight to you';
    if (mapped.length > 0) {
      const first = mapped[0];
      reasons.push(`Your router opened port ${portOf(first.external)} (${methodName(first.method)})`);
    }
    if (v6) reasons.push('Friends on IPv6 can reach you directly');
  } else if (status.externalAddresses.length > 0) {
    level = 'limited';
    headline = 'Friends can usually reach you';
    reasons.push(
      'Your router did not open a port, so connecting needs another device or friend that is online to help',
    );
  } else if (status.relay) {
    level = 'limited';
    headline = 'Friends can reach you through a relay';
    reasons.push('Your router did not open a port, so traffic goes through the relay you set');
  } else {
    level = 'none';
    headline = 'Friends may not be able to reach you';
    reasons.push('Your router did not open a port and no public address is known');
    if (stunCount === 0) reasons.push('No STUN servers are set');
  }

  const tips: string[] = [];
  if (mapped.length === 0 && !direct) {
    tips.push(
      port ? `Turn on UPnP or NAT-PMP in your router, or forward port ${port}` : 'Turn on UPnP or NAT-PMP in your router',
    );
  }
  if (stunCount === 0) tips.push('Add a STUN server');
  if (status.ipv6.state === 'unavailable') tips.push('IPv6 is not available on this network');
  if (direct && !helping.devices) {
    tips.push('This PC looks reachable, so it can help your other devices connect (Help my devices connect)');
  }
  return { level, headline, reasons, tips: tips.slice(0, MAX_TIPS) };
}
