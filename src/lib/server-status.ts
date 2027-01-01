import { invoke, isTauri } from '@tauri-apps/api/core';

export type ServerStatus = { state: 'loading' | 'unavailable' } | { state: 'running'; port: number };

export interface ServerStatusDeps {
  readServerStatus: () => Promise<unknown>;
}

const defaultDeps: ServerStatusDeps = {
  readServerStatus: () => (isTauri() ? invoke<unknown>('server_status') : Promise.resolve(null)),
};

export function parseServerStatus(value: unknown): ServerStatus {
  if (
    typeof value === 'object' &&
    value !== null &&
    'state' in value &&
    value.state === 'running' &&
    'port' in value &&
    typeof value.port === 'number' &&
    Number.isInteger(value.port) &&
    value.port > 0 &&
    value.port <= 65535
  ) {
    return { state: 'running', port: value.port };
  }
  return { state: 'unavailable' };
}

export async function loadServerStatus(deps: ServerStatusDeps = defaultDeps): Promise<ServerStatus> {
  try {
    return parseServerStatus(await deps.readServerStatus());
  } catch {
    return { state: 'unavailable' };
  }
}
