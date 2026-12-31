import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
  LOCALE_STORE_KEY,
  loadInitialLocale,
  persistLocalePreference,
  type LocalePersistenceDeps,
} from './locale-persistence';

function makeDeps(overrides: Partial<LocalePersistenceDeps> = {}): LocalePersistenceDeps {
  return {
    getOsLocale: vi.fn().mockResolvedValue('en-US'),
    readStoredLocale: vi.fn().mockResolvedValue(undefined),
    writeStoredLocale: vi.fn().mockResolvedValue(undefined),
    warn: vi.fn(),
    ...overrides,
  };
}

describe('loadInitialLocale', () => {
  it('uses valid stored preference over OS locale', async () => {
    const deps = makeDeps({
      getOsLocale: vi.fn().mockResolvedValue('en-US'),
      readStoredLocale: vi.fn().mockResolvedValue('ar'),
    });

    await expect(loadInitialLocale(deps)).resolves.toEqual({
      locale: 'ar',
      dir: 'rtl',
      source: 'stored',
    });
  });

  it('treats unreadable stored state as absent, logs it, and falls back to OS locale', async () => {
    const warn = vi.fn();
    const deps = makeDeps({
      getOsLocale: vi.fn().mockResolvedValue('en-GB'),
      readStoredLocale: vi.fn().mockRejectedValue(new Error('corrupt JSON')),
      warn,
    });

    await expect(loadInitialLocale(deps)).resolves.toEqual({
      locale: 'en',
      dir: 'ltr',
      source: 'os',
    });
    expect(warn).toHaveBeenCalledTimes(1);
  });

  it('treats OS locale failure as absent, logs it, and falls back to Arabic', async () => {
    const warn = vi.fn();
    const deps = makeDeps({
      getOsLocale: vi.fn().mockRejectedValue(new Error('os plugin unavailable')),
      readStoredLocale: vi.fn().mockResolvedValue(undefined),
      warn,
    });

    await expect(loadInitialLocale(deps)).resolves.toEqual({
      locale: 'ar',
      dir: 'rtl',
      source: 'default',
    });
    expect(warn).toHaveBeenCalledTimes(1);
  });
});

// Replies follow tauri-plugin-store 2.5.1: `load` discards read errors, only
// `reload` reports them, and errors arrive as their display string.
describe('loadInitialLocale through the Tauri plugins', () => {
  beforeEach(() => {
    vi.resetModules();
    vi.stubGlobal('window', globalThis);
    vi.stubGlobal('isTauri', true);
  });

  afterEach(() => {
    clearMocks();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  async function startWith(reload: () => void, stored?: unknown) {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    mockIPC((cmd) => {
      if (cmd === 'plugin:os|locale') return 'en-US';
      if (cmd === 'plugin:store|load') return 1;
      if (cmd === 'plugin:store|reload') return reload();
      if (cmd === 'plugin:store|get') return [stored ?? null, stored !== undefined];
      throw new Error(`Unexpected command: ${cmd}`);
    });
    const { loadInitialLocale: start } = await import('./locale-persistence');
    return { resolved: await start(), warn };
  }

  it('logs a corrupt store file and falls back to the OS locale', async () => {
    const { resolved, warn } = await startWith(() => {
      throw 'Failed to deserialize store. EOF while parsing a string at line 1 column 13';
    });

    expect(resolved).toEqual({ locale: 'en', dir: 'ltr', source: 'os' });
    expect(warn).toHaveBeenCalledTimes(1);
  });

  it('logs an unsupported stored value and falls back to the OS locale', async () => {
    const { resolved, warn } = await startWith(() => {}, 42);

    expect(resolved).toEqual({ locale: 'en', dir: 'ltr', source: 'os' });
    expect(warn).toHaveBeenCalledTimes(1);
  });

  it('stays quiet on first launch, when no store file exists', async () => {
    for (const message of [
      'No such file or directory (os error 2)',
      'The system cannot find the path specified. (os error 3)',
    ]) {
      vi.resetModules();
      const { resolved, warn } = await startWith(() => {
        throw message;
      });

      expect(resolved).toEqual({ locale: 'en', dir: 'ltr', source: 'os' });
      expect(warn).not.toHaveBeenCalled();
    }
  });

  it('restores the saved choice over the OS locale', async () => {
    const { resolved, warn } = await startWith(() => {}, 'ar');

    expect(resolved).toEqual({ locale: 'ar', dir: 'rtl', source: 'stored' });
    expect(warn).not.toHaveBeenCalled();
  });
});

describe('persistLocalePreference', () => {
  it('writes immediately and swallows/logs write errors', async () => {
    const writeStoredLocale = vi.fn().mockResolvedValue(undefined);
    const warn = vi.fn();
    await persistLocalePreference('en', makeDeps({ writeStoredLocale, warn }));
    expect(writeStoredLocale).toHaveBeenCalledWith('en');
    expect(LOCALE_STORE_KEY).toBe('locale');
    expect(warn).not.toHaveBeenCalled();

    const failingWrite = vi.fn().mockRejectedValue(new Error('disk full'));
    await expect(
      persistLocalePreference('ar', makeDeps({ writeStoredLocale: failingWrite, warn })),
    ).resolves.toBeUndefined();
    expect(warn).toHaveBeenCalledTimes(1);
  });
});
