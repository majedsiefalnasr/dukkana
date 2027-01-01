import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AppLocale } from './locale';

export const backupKinds = ['manual', 'safety', 'automatic'] as const;
export type BackupKind = (typeof backupKinds)[number];

export const backupStages = ['snapshotting', 'encrypting', 'writing', 'verifying', 'complete', 'failed'] as const;
export type BackupStage = (typeof backupStages)[number];

export const backupErrors = [
  'backup_target_unavailable',
  'backup_target_full',
  'backup_too_large',
  'backup_verification_failed',
  'backup_in_progress',
  'recovery_helper_unavailable',
  'storage_unavailable',
  'database_invalid',
  'operation_failed',
] as const;
export type BackupError = (typeof backupErrors)[number];

export const automaticScheduleStates = ['completed_today', 'due'] as const;
export type AutomaticScheduleState = (typeof automaticScheduleStates)[number];

export interface BackupStatus {
  defaultTarget: string;
  defaultSameDisk: boolean;
  lastSuccessAt: string | null;
  lastSuccessKind: BackupKind | null;
  lastAttemptAt: string | null;
  lastAttemptOutcome: 'success' | 'failure' | null;
  lastAttemptKind: BackupKind | null;
  automaticTarget: string | null;
  automaticEffectiveTarget: string;
  automaticSameDisk: boolean;
  automaticTargetAvailable: boolean;
  automaticSchedule: AutomaticScheduleState;
  automaticRetentionCount: number;
  automaticRetainedCopies: number;
  lastAutomaticSuccessAt: string | null;
  lastAutomaticAttemptAt: string | null;
  lastAutomaticAttemptOutcome: 'success' | 'failure' | null;
}

export interface BackupTargetInfo {
  path: string;
  exists: boolean;
  writable: boolean;
  sameDisk: boolean;
}

export interface BackupRecord {
  path: string;
  fileName: string;
  kind: BackupKind;
  schemaVersion: number;
  createdAt: string;
  sizeBytes: number;
  sameDisk: boolean;
  verified: boolean;
}

export type BackupCommandResult<T> = { ok: true; value: T } | { ok: false; error: BackupError };

function isBackupKind(value: unknown): value is BackupKind {
  return typeof value === 'string' && backupKinds.some((kind) => kind === value);
}

export function isBackupStage(value: unknown): value is BackupStage {
  return typeof value === 'string' && backupStages.some((stage) => stage === value);
}

export function parseBackupError(value: unknown): BackupError {
  if (typeof value === 'string' && backupErrors.some((error) => error === value)) {
    return value as BackupError;
  }
  return 'operation_failed';
}

function isAutomaticScheduleState(value: unknown): value is AutomaticScheduleState {
  return typeof value === 'string' && automaticScheduleStates.some((state) => state === value);
}

function isAttemptOutcome(value: unknown): value is 'success' | 'failure' {
  return value === 'success' || value === 'failure';
}

export function parseBackupStatus(value: unknown): BackupStatus | null {
  if (typeof value !== 'object' || value === null) return null;
  const record = value as Record<string, unknown>;
  if (
    typeof record.default_target !== 'string' ||
    typeof record.default_same_disk !== 'boolean' ||
    typeof record.automatic_effective_target !== 'string' ||
    typeof record.automatic_same_disk !== 'boolean' ||
    typeof record.automatic_target_available !== 'boolean' ||
    !isAutomaticScheduleState(record.automatic_schedule) ||
    typeof record.automatic_retention_count !== 'number' ||
    !Number.isSafeInteger(record.automatic_retention_count) ||
    record.automatic_retention_count < 1 ||
    typeof record.automatic_retained_copies !== 'number' ||
    !Number.isSafeInteger(record.automatic_retained_copies) ||
    record.automatic_retained_copies < 0
  ) {
    return null;
  }
  const lastSuccessAt = typeof record.last_success_at === 'string' ? record.last_success_at : null;
  const lastSuccessKind = isBackupKind(record.last_success_kind) ? record.last_success_kind : null;
  const lastAttemptAt = typeof record.last_attempt_at === 'string' ? record.last_attempt_at : null;
  const lastAttemptOutcome = isAttemptOutcome(record.last_attempt_outcome) ? record.last_attempt_outcome : null;
  const lastAttemptKind = isBackupKind(record.last_attempt_kind) ? record.last_attempt_kind : null;
  const automaticTarget = typeof record.automatic_target === 'string' ? record.automatic_target : null;
  const lastAutomaticSuccessAt =
    typeof record.last_automatic_success_at === 'string' ? record.last_automatic_success_at : null;
  const lastAutomaticAttemptAt =
    typeof record.last_automatic_attempt_at === 'string' ? record.last_automatic_attempt_at : null;
  const lastAutomaticAttemptOutcome = isAttemptOutcome(record.last_automatic_attempt_outcome)
    ? record.last_automatic_attempt_outcome
    : null;
  return {
    defaultTarget: record.default_target,
    defaultSameDisk: record.default_same_disk,
    lastSuccessAt,
    lastSuccessKind,
    lastAttemptAt,
    lastAttemptOutcome,
    lastAttemptKind,
    automaticTarget,
    automaticEffectiveTarget: record.automatic_effective_target,
    automaticSameDisk: record.automatic_same_disk,
    automaticTargetAvailable: record.automatic_target_available,
    automaticSchedule: record.automatic_schedule,
    automaticRetentionCount: record.automatic_retention_count,
    automaticRetainedCopies: record.automatic_retained_copies,
    lastAutomaticSuccessAt,
    lastAutomaticAttemptAt,
    lastAutomaticAttemptOutcome,
  };
}

export function parseBackupTargetInfo(value: unknown): BackupTargetInfo | null {
  if (typeof value !== 'object' || value === null) return null;
  const record = value as Record<string, unknown>;
  if (
    typeof record.path !== 'string' ||
    typeof record.exists !== 'boolean' ||
    typeof record.writable !== 'boolean' ||
    typeof record.same_disk !== 'boolean'
  ) {
    return null;
  }
  return {
    path: record.path,
    exists: record.exists,
    writable: record.writable,
    sameDisk: record.same_disk,
  };
}

export function parseBackupRecord(value: unknown): BackupRecord | null {
  if (typeof value !== 'object' || value === null) return null;
  const record = value as Record<string, unknown>;
  if (
    typeof record.path !== 'string' ||
    typeof record.file_name !== 'string' ||
    !isBackupKind(record.kind) ||
    typeof record.schema_version !== 'number' ||
    !Number.isSafeInteger(record.schema_version) ||
    record.schema_version <= 0 ||
    typeof record.created_at !== 'string' ||
    typeof record.size_bytes !== 'number' ||
    !Number.isSafeInteger(record.size_bytes) ||
    record.size_bytes < 0 ||
    typeof record.same_disk !== 'boolean' ||
    typeof record.verified !== 'boolean'
  ) {
    return null;
  }
  return {
    path: record.path,
    fileName: record.file_name,
    kind: record.kind,
    schemaVersion: record.schema_version,
    createdAt: record.created_at,
    sizeBytes: record.size_bytes,
    sameDisk: record.same_disk,
    verified: record.verified,
  };
}

export function formatLocalTimestamp(isoUtc: string, locale: AppLocale, timeZone?: string): string {
  const date = new Date(isoUtc);
  if (Number.isNaN(date.getTime())) return isoUtc;
  const tag = locale === 'ar' ? 'ar-u-nu-latn' : 'en-u-nu-latn';
  return new Intl.DateTimeFormat(tag, {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    numberingSystem: 'latn',
    ...(timeZone ? { timeZone } : {}),
  }).format(date);
}

async function invokeParsed<T>(
  command: string,
  args: Record<string, unknown> | undefined,
  parse: (value: unknown) => T | null,
): Promise<BackupCommandResult<T>> {
  if (!isTauri()) return { ok: false, error: 'operation_failed' };
  try {
    const raw: unknown = await invoke(command, args);
    const parsed = parse(raw);
    if (parsed === null) return { ok: false, error: 'operation_failed' };
    return { ok: true, value: parsed };
  } catch (error) {
    return { ok: false, error: parseBackupError(error) };
  }
}

export const loadBackupStatus = () => invokeParsed('backup_status', undefined, parseBackupStatus);

export const inspectBackupTarget = (targetPath: string | null) =>
  invokeParsed('backup_inspect_target', { targetPath }, parseBackupTargetInfo);

export const createManualBackup = (targetPath: string | null) =>
  invokeParsed('backup_create_manual', { targetPath }, parseBackupRecord);

export const setAutomaticBackupTarget = (targetPath: string | null) =>
  invokeParsed('backup_set_automatic_target', { targetPath }, parseBackupTargetInfo);

export const runAutomaticBackupIfDue = async (): Promise<BackupCommandResult<BackupRecord | null>> => {
  if (!isTauri()) return { ok: false, error: 'operation_failed' };
  try {
    const raw: unknown = await invoke('backup_run_automatic_if_due');
    if (raw === null || raw === undefined) return { ok: true, value: null };
    const parsed = parseBackupRecord(raw);
    if (parsed === null) return { ok: false, error: 'operation_failed' };
    return { ok: true, value: parsed };
  } catch (error) {
    return { ok: false, error: parseBackupError(error) };
  }
};

export async function subscribeBackupProgress(
  onStage: (stage: BackupStage, kind?: BackupKind) => void,
): Promise<UnlistenFn> {
  if (!isTauri()) return () => {};
  return listen<unknown>('backup-progress', (event) => {
    const payload = event.payload;
    if (typeof payload === 'object' && payload !== null && 'stage' in payload && isBackupStage(payload.stage)) {
      const kind = 'kind' in payload && isBackupKind(payload.kind) ? payload.kind : undefined;
      onStage(payload.stage, kind);
    }
  });
}
