// The mock `lapis-discord` status: connected, showing while the presence is on, or the
// standing problem the page was opened with (`?discord=no-app-id`). A config save that changes
// what is shown emits `statusChanged`, like the extension does.

import type { DiscordStatus, DiscordStatusApi } from '../discord-types';
import type { EngineEvent } from '../types';

const ID = 'lapis-discord';

interface Host {
  emit: (event: EngineEvent) => void;
  problems: Record<string, { code: string; message: string }>;
  /** The stored `lapis-discord` config value. */
  config: () => Promise<Record<string, unknown>>;
}

export function createMockDiscordStatus(host: Host): { api: DiscordStatusApi; configSet: (id: string) => Promise<void> } {
  let last: string | null = null;

  const current = async (): Promise<DiscordStatus> => {
    const problem = host.problems[ID];
    if (problem) return { discord: 'disconnected', showing: false, problem, extension: 'running' };
    const config = await host.config();
    const showing = config.enabled !== false && config.privacy !== 'off';
    return { discord: 'connected', showing, extension: 'running' };
  };

  return {
    api: {
      discordStatus: async () => {
        const status = await current();
        last = JSON.stringify(status);
        return status;
      },
    },
    configSet: async (id) => {
      if (id.toLowerCase() !== ID) return;
      const status = await current();
      const key = JSON.stringify(status);
      if (key === last) return;
      last = key;
      const { extension: _own, ...params } = status;
      host.emit({ type: 'extensionNotification', id: ID, method: 'statusChanged', params });
    },
  };
}
