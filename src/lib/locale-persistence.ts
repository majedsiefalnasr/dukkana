import { isTauri } from '@tauri-apps/api/core';
import { locale as getTauriOsLocale } from '@tauri-apps/plugin-os';
import { load, type Store } from '@tauri-apps/plugin-store';
import { resolveLocale, type AppLocale, type ResolvedLocale } from './locale';

export const LOCALE_STORE_FILE = 'preferences.json';
export const LOCALE_STORE_KEY = 'locale';

export interface LocalePersistenceDeps {
  getOsLocale: () => Promise<string | null>;
  readStoredLocale: () => Promise<unknown>;
  writeStoredLocale: (locale: AppLocale) => Promise<void>;
  warn: (message: string, error?: unknown) => void;
}

let cachedStore: Store | null = null;

async function getStoreForRead(): Promise<Store> {
  if (cachedStore) return cachedStore;
  cachedStore = await load(LOCALE_STORE_FILE, { autoSave: false, defaults: {} });
  return cachedStore;
}

async function getStoreForWrite(): Promise<Store> {
  try {
    return await getStoreForRead();
  } catch {
    cachedStore = await load(LOCALE_STORE_FILE, {
      autoSave: false,
      defaults: {},
      createNew: true,
    });
    return cachedStore;
  }
}

const defaultDeps: LocalePersistenceDeps = {
  async getOsLocale() {
    if (isTauri()) {
      return getTauriOsLocale();
    }
    return typeof navigator !== 'undefined' ? navigator.language || null : null;
  },
  async readStoredLocale() {
    if (!isTauri()) {
      return undefined;
    }
    const store = await getStoreForRead();
    return store.get<unknown>(LOCALE_STORE_KEY);
  },
  async writeStoredLocale(locale: AppLocale) {
    if (!isTauri()) {
      return;
    }
    const store = await getStoreForWrite();
    await store.set(LOCALE_STORE_KEY, locale);
    await store.save();
  },
  warn(message: string, error?: unknown) {
    console.warn(message, error);
  },
};

export async function loadInitialLocale(
  deps: LocalePersistenceDeps = defaultDeps,
): Promise<ResolvedLocale> {
  let osLocale: string | null = null;
  let storedLocale: unknown = undefined;

  try {
    osLocale = await deps.getOsLocale();
  } catch (error) {
    deps.warn('Failed to read OS locale; falling back to default locale.', error);
  }

  try {
    storedLocale = await deps.readStoredLocale();
  } catch (error) {
    deps.warn('Failed to read stored locale preference; treating as absent.', error);
  }

  return resolveLocale(osLocale, storedLocale);
}

export async function persistLocalePreference(
  locale: AppLocale,
  deps: LocalePersistenceDeps = defaultDeps,
): Promise<void> {
  try {
    await deps.writeStoredLocale(locale);
  } catch (error) {
    deps.warn('Failed to persist locale preference.', error);
  }
}
