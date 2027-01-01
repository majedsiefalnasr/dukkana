import { describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import {
  applyCurrentDatabaseReply,
  confirmDatabase,
  initializeDatabase,
  loadDatabaseStatus,
  loadRecoveryKey,
  parseDatabaseStatus,
  requestRecoveryKeyRedisplay,
  restoreBackup,
} from './database-status';

vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true, invoke: vi.fn() }));
const native = vi.mocked(invoke);
const syntheticKey = 'AGE-SECRET-KEY-PQ-1' + 'Q'.repeat(52) + 'AE0WQE';

describe('database status IPC', () => {
  it('allows only validated fields, excluding secrets', () => {
    expect(
      parseDatabaseStatus({
        state: 'ready',
        database_id: 'b'.repeat(64),
        schema_version: 1,
        recovery_key: syntheticKey,
      }),
    ).toEqual({ state: 'ready', databaseId: 'b'.repeat(64), schemaVersion: 1 });
    expect(parseDatabaseStatus({ state: 'confirmation_required', key: syntheticKey })).toEqual({
      state: 'confirmation_required',
    });
    expect(parseDatabaseStatus({ state: 'recovery_required', reason: 'key_denied', secret: syntheticKey })).toEqual({
      state: 'recovery_required',
      reason: 'key_denied',
    });
  });
  it.each([
    null,
    { state: 'ready', database_id: 'x', schema_version: 0 },
    { state: 'recovery_required', reason: syntheticKey },
  ])('rejects invalid status %j', (value) => {
    expect(parseDatabaseStatus(value)).toEqual({ state: 'recovery_required', reason: 'operation_failed' });
  });
  it('requires confirmation and resumes pending setup through native status', async () => {
    native.mockReset();
    native.mockResolvedValueOnce({ state: 'confirmation_required' });
    expect(await initializeDatabase()).toEqual({ state: 'confirmation_required' });
    native.mockResolvedValueOnce({ state: 'confirmation_required' });
    expect(await loadDatabaseStatus()).toEqual({ state: 'confirmation_required' });
    native.mockResolvedValueOnce(syntheticKey);
    expect(await loadRecoveryKey()).toBe(syntheticKey);
    await confirmDatabase(false);
    expect(native).not.toHaveBeenCalledWith('database_confirm', expect.anything());
    native.mockResolvedValueOnce({ state: 'ready', database_id: 'b'.repeat(64), schema_version: 1 });
    expect((await confirmDatabase(true)).state).toBe('ready');
    expect(native).toHaveBeenCalledWith('database_confirm', { saved: true });
    native.mockRejectedValueOnce('operation_failed');
    expect(await loadRecoveryKey()).toBeNull();
  });
  it('ignores a delayed secret after leaving the view', async () => {
    let resolve!: (key: string) => void;
    const pending = new Promise<string>((done) => {
      resolve = done;
    });
    const request = { current: 0 };
    const apply = vi.fn();
    const reply = applyCurrentDatabaseReply(request, pending, apply);
    request.current++;
    resolve(syntheticKey);
    await reply;
    expect(apply).not.toHaveBeenCalled();
  });
  it('accepts only a ready restore response and allowlisted errors', async () => {
    native.mockReset();
    const ready = { state: 'ready', database_id: 'b'.repeat(64), schema_version: 1 };
    const submit = () => restoreBackup('/snapshot.age', syntheticKey, true, '/safety');
    native.mockResolvedValueOnce(ready);
    expect(await submit()).toEqual({ state: 'ready', databaseId: 'b'.repeat(64), schemaVersion: 1 });
    expect(native).toHaveBeenCalledWith('restore_backup', {
      archivePath: '/snapshot.age',
      recoveryKey: syntheticKey,
      confirmed: true,
      safetyTarget: '/safety',
    });
    for (const malformed of [null, { ...ready, secret: syntheticKey }, { state: 'setup_required' }]) {
      native.mockResolvedValueOnce(malformed);
      expect(await submit()).toEqual({ state: 'recovery_required', reason: 'operation_failed' });
    }
    native.mockRejectedValueOnce('restore_safety_backup_failed');
    expect(await submit()).toEqual({ state: 'recovery_required', reason: 'restore_safety_backup_failed' });
    for (const reason of [
      'restore_preservation_failed',
      'restore_preservation_full',
      'restore_preservation_unavailable',
    ]) {
      native.mockRejectedValueOnce(reason);
      expect(await submit()).toEqual({ state: 'recovery_required', reason });
      expect(parseDatabaseStatus({ state: 'recovery_required', reason, secret: syntheticKey })).toEqual({
        state: 'recovery_required',
        reason,
      });
    }
    native.mockRejectedValueOnce(syntheticKey);
    expect(await submit()).toEqual({ state: 'recovery_required', reason: 'operation_failed' });
  });
  it('never returns a secret from a re-display request', async () => {
    native.mockReset();
    native.mockResolvedValueOnce('verification_unavailable');
    expect(await requestRecoveryKeyRedisplay()).toBe('verification_unavailable');
    expect(native).toHaveBeenCalledWith('database_recovery_key_redisplay');
    for (const reply of [syntheticKey, { key: syntheticKey }, null]) {
      native.mockResolvedValueOnce(reply);
      expect(await requestRecoveryKeyRedisplay()).toBe('failed');
    }
    native.mockRejectedValueOnce(syntheticKey);
    expect(await requestRecoveryKeyRedisplay()).toBe('failed');
  });
  it('rejects malformed key replies and hides native error payloads', async () => {
    native.mockResolvedValueOnce(syntheticKey.slice(0, -1) + 'P');
    expect(await loadRecoveryKey()).toBeNull();
    native.mockResolvedValueOnce({ key: syntheticKey });
    expect(await loadRecoveryKey()).toBeNull();
    native.mockRejectedValueOnce(syntheticKey);
    expect(await loadDatabaseStatus()).toEqual({ state: 'recovery_required', reason: 'operation_failed' });
  });
});
