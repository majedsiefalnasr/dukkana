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
  'recovery_helper_unavailable',
  'backup_target_unavailable',
  'backup_target_full',
  'backup_too_large',
  'backup_verification_failed',
  'backup_in_progress',
  'restore_safety_backup_failed',
  'restore_safety_backup_full',
  'restore_safety_backup_unavailable',
  'restore_confirmation_required',
  'restore_preservation_failed',
  'restore_preservation_full',
  'restore_preservation_unavailable',
] as const;
export type Reason = (typeof reasons)[number];
export type DatabaseStatus =
  | { state: 'loading' | 'setup_required' | 'confirmation_required' }
  | { state: 'ready'; databaseId: string; schemaVersion: number }
  | { state: 'recovery_required'; reason: Reason };
export type RestoreMode = 'first' | 'existing' | 'exceptional';
// Mirrors the native eligibility rule: the current data or its key is unusable.
const exceptionalReasons: readonly Reason[] = [
  'key_missing',
  'key_denied',
  'key_unavailable',
  'key_invalid',
  'database_missing',
  'database_invalid',
  'schema_unsupported',
  'migration_failed',
];
export function restoreMode(status: DatabaseStatus): RestoreMode | null {
  if (status.state === 'setup_required') return 'first';
  if (status.state === 'ready') return 'existing';
  return status.state === 'recovery_required' && exceptionalReasons.includes(status.reason) ? 'exceptional' : null;
}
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
export async function restoreBackup(
  archivePath: string,
  recoveryKey: string,
  confirmed: boolean,
  safetyTarget: string | null,
): Promise<DatabaseStatus> {
  try {
    if (!isTauri()) return unavailable;
    const value: unknown = await invoke('restore_backup', { archivePath, recoveryKey, confirmed, safetyTarget });
    if (typeof value !== 'object' || value === null || Object.keys(value).length !== 3) return unavailable;
    const result = parseDatabaseStatus(value);
    return result.state === 'ready' ? result : unavailable;
  } catch (error) {
    return reasons.some((reason) => reason === error)
      ? { state: 'recovery_required', reason: error as Reason }
      : unavailable;
  }
}

export function validRecoveryKey(value: unknown): value is string {
  if (typeof value !== 'string' || !/^AGE-SECRET-KEY-PQ-1[QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L]{58}$/.test(value))
    return false;
  const alphabet = 'qpzry9x8gf2tvdw0s3jn54khce6mua7l';
  const hrp = 'age-secret-key-pq-';
  const bytes = [...hrp].map((char) => char.charCodeAt(0));
  const values = [
    ...bytes.map((byte) => byte >> 5),
    0,
    ...bytes.map((byte) => byte & 31),
    ...[...value.slice(19).toLowerCase()].map((char) => alphabet.indexOf(char)),
  ];
  let checksum = 1;
  for (const digit of values) {
    const top = checksum >>> 25;
    checksum = ((checksum & 0x1ffffff) << 5) ^ digit;
    [0x3b6a57b2, 0x26508e6d, 0x1ea119fa, 0x3d4233dd, 0x2a1462b3].forEach((generator, index) => {
      if ((top >>> index) & 1) checksum ^= generator;
    });
  }
  return checksum === 1;
}

export async function loadRecoveryKey(): Promise<string | null> {
  try {
    const value: unknown = isTauri() ? await invoke('database_recovery_key') : null;
    return validRecoveryKey(value) ? value : null;
  } catch {
    return null;
  }
}

export type RecoveryKeyRedisplay = 'verification_unavailable' | 'failed';
// M1 has no approved OS verification, so no native reply is ever treated as a key here.
export async function requestRecoveryKeyRedisplay(): Promise<RecoveryKeyRedisplay> {
  try {
    const value: unknown = isTauri() ? await invoke('database_recovery_key_redisplay') : null;
    return value === 'verification_unavailable' ? value : 'failed';
  } catch {
    return 'failed';
  }
}

// Ignore a native reply after a setup view has been hidden, replaced or unmounted.
export async function applyCurrentDatabaseReply<T>(
  request: { current: number },
  pending: Promise<T>,
  apply: (value: T) => void,
): Promise<void> {
  const ticket = ++request.current;
  const result = await pending;
  if (ticket === request.current) apply(result);
}
