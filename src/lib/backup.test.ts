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
} from './backup';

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
        path: '/mnt/usb/dukkana-backup-manual-20270101T120000Z-deadbeef.age',
        file_name: 'dukkana-backup-manual-20270101T120000Z-deadbeef.age',
        kind: 'manual',
        schema_version: 1,
        created_at: '2027-01-01T12:00:00.000Z',
        size_bytes: 12345,
        same_disk: false,
        verified: true,
      }),
    ).toEqual({
      path: '/mnt/usb/dukkana-backup-manual-20270101T120000Z-deadbeef.age',
      fileName: 'dukkana-backup-manual-20270101T120000Z-deadbeef.age',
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
    expect(parseBackupTargetInfo({ path: '/tmp' })).toBeNull();
    expect(parseBackupRecord({ kind: 'unknown' })).toBeNull();
    expect(parseBackupError('secret-internal-path')).toBe('operation_failed');
    expect(parseBackupError('backup_target_full')).toBe('backup_target_full');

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
    });
    expect(await loadBackupStatus()).toMatchObject({ ok: true });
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
