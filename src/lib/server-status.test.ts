import { describe, expect, it, vi } from 'vitest';
import i18n from './i18n';
import { loadServerStatus, parseServerStatus } from './server-status';

describe('parseServerStatus', () => {
  it('accepts a running loopback server with a valid port', () => {
    expect(parseServerStatus({ state: 'running', port: 43210 })).toEqual({
      state: 'running',
      port: 43210,
    });
  });

  it.each([
    null,
    undefined,
    'running',
    {},
    { state: 'unavailable' },
    { state: 'loading' },
    { state: 'running' },
    { state: 'running', port: 0 },
    { state: 'running', port: 65536 },
    { state: 'running', port: 43210.5 },
    { state: 'running', port: '43210' },
  ])('treats invalid payload %j as unavailable', (payload) => {
    expect(parseServerStatus(payload)).toEqual({ state: 'unavailable' });
  });
});

describe('loadServerStatus', () => {
  it('returns running status when native invoke succeeds with valid payload', async () => {
    const readServerStatus = vi.fn().mockResolvedValue({ state: 'running', port: 51234 });
    await expect(loadServerStatus({ readServerStatus })).resolves.toEqual({
      state: 'running',
      port: 51234,
    });
    expect(readServerStatus).toHaveBeenCalledTimes(1);
  });

  it('returns unavailable when native invoke rejects', async () => {
    const readServerStatus = vi.fn().mockRejectedValue(new Error('ipc failed'));
    await expect(loadServerStatus({ readServerStatus })).resolves.toEqual({
      state: 'unavailable',
    });
  });

  it('returns unavailable when native invoke resolves to an unexpected value', async () => {
    const readServerStatus = vi.fn().mockResolvedValue({ state: 'running', port: -1 });
    await expect(loadServerStatus({ readServerStatus })).resolves.toEqual({
      state: 'unavailable',
    });
  });
});

describe('server status translations', () => {
  it('provides non-empty distinct Arabic and English messages', () => {
    for (const key of ['server.label', 'server.loading', 'server.running', 'server.unavailable']) {
      const ar = i18n.t(key, { lng: 'ar' });
      const en = i18n.t(key, { lng: 'en' });
      expect(ar).toBeTruthy();
      expect(en).toBeTruthy();
      expect(ar).not.toBe(key);
      expect(en).not.toBe(key);
      expect(ar).not.toBe(en);
    }
  });
});
