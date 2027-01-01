import { invoke, isTauri } from '@tauri-apps/api/core';

const reasons = [
  'storage_unavailable',
  'already_owned',
  'key_missing',
  'key_denied',
  'key_unavailable',
  'key_invalid',
  'database_missing',
  'database_invalid',
  'encryption_unavailable',
  'schema_unsupported',
  'migration_failed',
  'operation_failed',
] as const;
type Reason = (typeof reasons)[number];
export type DatabaseStatus =
  | { state: 'loading' | 'setup_required' | 'confirmation_required' }
  | { state: 'ready'; databaseId: string; schemaVersion: number }
  | { state: 'recovery_required'; reason: Reason };
const unavailable: DatabaseStatus = { state: 'recovery_required', reason: 'operation_failed' };

export function parseDatabaseStatus(value: unknown): DatabaseStatus {
  if (typeof value !== 'object' || value === null || !('state' in value)) return unavailable;
  if (value.state === 'setup_required' || value.state === 'confirmation_required') return { state: value.state };
  if (
    value.state === 'ready' &&
    'database_id' in value &&
    typeof value.database_id === 'string' &&
    /^[a-f0-9]{64}$/.test(value.database_id) &&
    'schema_version' in value &&
    typeof value.schema_version === 'number' &&
    Number.isSafeInteger(value.schema_version) &&
    value.schema_version > 0
  ) {
    return { state: 'ready', databaseId: value.database_id, schemaVersion: value.schema_version };
  }
  if (value.state === 'recovery_required' && 'reason' in value && reasons.some((reason) => reason === value.reason))
    return { state: 'recovery_required', reason: value.reason as Reason };
  return unavailable;
}

async function statusCommand(command: string, args?: Record<string, unknown>): Promise<DatabaseStatus> {
  try {
    return parseDatabaseStatus(isTauri() ? await invoke(command, args) : null);
  } catch {
    return unavailable;
  }
}
export const loadDatabaseStatus = () => statusCommand('database_status');
export const initializeDatabase = () => statusCommand('database_initialize');
export const confirmDatabase = (saved: boolean) =>
  saved ? statusCommand('database_confirm', { saved }) : Promise.resolve(unavailable);
export async function loadRecoveryKey(): Promise<string | null> {
  try {
    const value: unknown = isTauri() ? await invoke('database_recovery_key') : null;
    return typeof value === 'string' && /^[a-f0-9]{64}$/.test(value) ? value : null;
  } catch {
    return null;
  }
}
