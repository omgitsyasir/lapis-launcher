// The request `launchGame` gets: run attributes are sent only when there are some.

import type { LaunchRequest } from './types';

export function launchRequest(
  gameId: string,
  action?: string,
  attributes?: Record<string, string>,
): LaunchRequest {
  return {
    gameId,
    action,
    ...(attributes && Object.keys(attributes).length > 0 ? { attributes } : {}),
  };
}
