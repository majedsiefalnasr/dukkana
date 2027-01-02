import { describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import {
  createManualBackup,
  formatLocalTimestamp,
  inspectBackupTarget,
  loadBackupStatus,
  parseBackupError,
  parseBackupRecord,
  parseBackupStatus,
  parseBackupTargetInfo,
  runAutomaticBackupIfDue,
  setAutomaticBackupTarget,
  subscribeBackupProgress,
} from './backup';
import { listen } from '@tauri-apps/api/event';

vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true, invoke: vi.fn() }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => {}) }));
const native = vi.mocked(invoke);

describe('backup IPC helpers', () => {
  it('parses valid status, target info, and record while dropping unexpected fields', () => {
    expect(
      parseBackupStatus({
        default_target: '/tmp/backups',
        default_same_disk: true,
        last_success_at: '2027-01-01T12:00:00.000Z',
        last_success_kind: 'manual',
        last_attempt_at: '2027-01-01T12:05:00.000Z',
        last_attempt_outcome: 'failure',
        last_attempt_kind: 'manual',
        automatic_target: '/mnt/usb/auto',
        automatic_effective_target: '/mnt/usb/auto',
        automatic_same_disk: false,
        automatic_target_available: true,
        automatic_schedule: 'completed_today',
        automatic_retention_count: 7,
        automatic_retained_copies: 3,
        last_automatic_success_at: '2027-01-01T11:00:00.000Z',
        last_automatic_attempt_at: '2027-01-01T11:00:00.000Z',
        last_automatic_attempt_outcome: 'success',
        recovery_key: 'AGE-SECRET-KEY-PQ-SHOULD-NOT-PASS',
      }),
    ).toEqual({
      defaultTarget: '/tmp/backups',
      defaultSameDisk: true,
      lastSuccessAt: '2027-01-01T12:00:00.000Z',
      lastSuccessKind: 'manual',
      lastAttemptAt: '2027-01-01T12:05:00.000Z',
      lastAttemptOutcome: 'failure',
      lastAttemptKind: 'manual',
      automaticTarget: '/mnt/usb/auto',
      automaticEffectiveTarget: '/mnt/usb/auto',
      automaticSameDisk: false,
      automaticTargetAvailable: true,
      automaticSchedule: 'completed_today',
      automaticRetentionCount: 7,
      automaticRetainedCopies: 3,
      lastAutomaticSuccessAt: '2027-01-01T11:00:00.000Z',
      lastAutomaticAttemptAt: '2027-01-01T11:00:00.000Z',
      lastAutomaticAttemptOutcome: 'success',
    });

    expect(
      parseBackupTargetInfo({
        path: '/mnt/usb',
        exists: true,
        writable: true,
        same_disk: false,
      }),
    ).toEqual({
      path: '/mnt/usb',
      exists: true,
      writable: true,
      sameDisk: false,
    });

    expect(
      parseBackupRecord({
        path: '/mnt/usb/dukkana-backup-manual-20270101T120000Z-deadbeef-ffe054fe7ae0.age',
        file_name: 'dukkana-backup-manual-20270101T120000Z-deadbeef-ffe054fe7ae0.age',
        kind: 'manual',
        schema_version: 1,
        created_at: '2027-01-01T12:00:00.000Z',
        size_bytes: 12345,
        same_disk: false,
        verified: true,
      }),
    ).toEqual({
      path: '/mnt/usb/dukkana-backup-manual-20270101T120000Z-deadbeef-ffe054fe7ae0.age',
      fileName: 'dukkana-backup-manual-20270101T120000Z-deadbeef-ffe054fe7ae0.age',
      kind: 'manual',
      schemaVersion: 1,
      createdAt: '2027-01-01T12:00:00.000Z',
      sizeBytes: 12345,
      sameDisk: false,
      verified: true,
    });
  });

  it('rejects malformed payloads and hides unknown native error text', async () => {
    expect(parseBackupStatus(null)).toBeNull();
    const validStatus = {
      default_target: '/tmp/backups',
      default_same_disk: true,
      last_success_at: null,
      last_success_kind: null,
      last_attempt_at: null,
      last_attempt_outcome: null,
      last_attempt_kind: null,
      automatic_target: null,
      automatic_effective_target: '/tmp/backups',
      automatic_same_disk: true,
      automatic_target_available: true,
      automatic_schedule: 'due',
      automatic_retention_count: 7,
      automatic_retained_copies: 0,
      last_automatic_success_at: null,
      last_automatic_attempt_at: null,
      last_automatic_attempt_outcome: null,
    };
    expect(parseBackupStatus({ ...validStatus, automatic_schedule: 'hourly' })).toBeNull();
    expect(parseBackupStatus({ ...validStatus, automatic_retained_copies: -1 })).toBeNull();
    expect(parseBackupStatus({ ...validStatus, automatic_retention_count: 0 })).toBeNull();
    expect(parseBackupTargetInfo({ path: '/tmp' })).toBeNull();
    expect(parseBackupRecord({ kind: 'unknown' })).toBeNull();
    expect(parseBackupError('secret-internal-path')).toBe('operation_failed');
    expect(parseBackupError('backup_target_full')).toBe('backup_target_full');
    expect(parseBackupError('backup_in_progress')).toBe('backup_in_progress');

    native.mockReset();
    native.mockRejectedValueOnce('backup_target_unavailable');
    expect(await inspectBackupTarget('/missing')).toEqual({ ok: false, error: 'backup_target_unavailable' });

    native.mockRejectedValueOnce('AGE-SECRET-KEY-PQ-1LEAK');
    expect(await createManualBackup(null)).toEqual({ ok: false, error: 'operation_failed' });

    native.mockResolvedValueOnce({
      default_target: '/tmp/backups',
      default_same_disk: true,
      last_success_at: null,
      last_success_kind: null,
      last_attempt_at: null,
      last_attempt_outcome: null,
      last_attempt_kind: null,
      automatic_target: null,
      automatic_effective_target: '/tmp/backups',
      automatic_same_disk: true,
      automatic_target_available: true,
      automatic_schedule: 'due',
      automatic_retention_count: 7,
      automatic_retained_copies: 0,
      last_automatic_success_at: null,
      last_automatic_attempt_at: null,
      last_automatic_attempt_outcome: null,
    });
    expect(await loadBackupStatus()).toMatchObject({ ok: true });

    native.mockResolvedValueOnce({
      path: '/mnt/usb',
      exists: true,
      writable: true,
      same_disk: false,
    });
    expect(await setAutomaticBackupTarget('/mnt/usb')).toEqual({
      ok: true,
      value: { path: '/mnt/usb', exists: true, writable: true, sameDisk: false },
    });

    native.mockResolvedValueOnce(null);
    expect(await runAutomaticBackupIfDue()).toEqual({ ok: true, value: null });

    native.mockRejectedValueOnce('backup_in_progress');
    expect(await runAutomaticBackupIfDue()).toEqual({ ok: false, error: 'backup_in_progress' });

    const listenMock = vi.mocked(listen);
    listenMock.mockClear();
    const received: Array<{ stage: string; kind: string | undefined }> = [];
    await subscribeBackupProgress((stage, kind) => received.push({ stage, kind }));
    const handler = listenMock.mock.calls[0]?.[1] as ((event: { payload: unknown }) => void) | undefined;
    handler?.({ payload: { stage: 'complete', kind: 'automatic' } });
    handler?.({ payload: { stage: 'failed', kind: 'manual' } });
    expect(received).toEqual([
      { stage: 'complete', kind: 'automatic' },
      { stage: 'failed', kind: 'manual' },
    ]);
  });

  it('formats UTC timestamps in local timezone using Latin digits in both locales', () => {
    const utc = '2027-01-01T22:30:00.000Z';
    const ar = formatLocalTimestamp(utc, 'ar', 'Asia/Riyadh');
    const en = formatLocalTimestamp(utc, 'en', 'Asia/Riyadh');
    // 22:30 UTC in Asia/Riyadh (UTC+3) is 2027-01-02 01:30
    expect(ar).toContain('2027');
    expect(ar).toContain('02');
    expect(ar).not.toMatch(/[\u0660-\u0669]/);
    expect(en).toContain('2027');
    expect(en).toContain('02');
  });
});
