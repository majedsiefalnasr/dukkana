export type AppLocale = 'ar' | 'en';
export type Direction = 'rtl' | 'ltr';
export type LocaleSource = 'stored' | 'os' | 'default';

export interface ResolvedLocale {
  locale: AppLocale;
  dir: Direction;
  source: LocaleSource;
}

export function getDirection(locale: AppLocale): Direction {
  return locale === 'ar' ? 'rtl' : 'ltr';
}

export function parseStoredLocale(value: unknown): AppLocale | null {
  if (value === 'ar' || value === 'en') {
    return value;
  }
  return null;
}

export function resolveLocale(
  osLocale: string | null | undefined,
  storedPreference: unknown,
): ResolvedLocale {
  try {
    const stored = parseStoredLocale(storedPreference);
    if (stored !== null) {
      return { locale: stored, dir: getDirection(stored), source: 'stored' };
    }

    if (typeof osLocale === 'string') {
      const normalized = osLocale.trim().toLowerCase();
      if (normalized.length > 0) {
        const primary = normalized.split(/[-_]/)[0];
        const locale: AppLocale = primary === 'en' ? 'en' : 'ar';
        return { locale, dir: getDirection(locale), source: 'os' };
      }
    }
  } catch {
    // Fall through to safe Arabic default without blocking startup.
  }

  return { locale: 'ar', dir: 'rtl', source: 'default' };
}
