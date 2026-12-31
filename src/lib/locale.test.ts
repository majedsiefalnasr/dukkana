import { describe, expect, it } from 'vitest';
import { getDirection, parseStoredLocale, resolveLocale } from './locale';

describe('getDirection', () => {
  it('maps Arabic to rtl and English to ltr', () => {
    expect(getDirection('ar')).toBe('rtl');
    expect(getDirection('en')).toBe('ltr');
  });
});

describe('parseStoredLocale', () => {
  it('accepts valid stored locale codes', () => {
    expect(parseStoredLocale('ar')).toBe('ar');
    expect(parseStoredLocale('en')).toBe('en');
  });

  it('rejects absent, unsupported, and unreadable stored values', () => {
    expect(parseStoredLocale(null)).toBeNull();
    expect(parseStoredLocale(undefined)).toBeNull();
    expect(parseStoredLocale('')).toBeNull();
    expect(parseStoredLocale('fr')).toBeNull();
    expect(parseStoredLocale('ar-EG')).toBeNull();
    expect(parseStoredLocale('EN')).toBeNull();
    expect(parseStoredLocale(42)).toBeNull();
    expect(parseStoredLocale(true)).toBeNull();
    expect(parseStoredLocale({})).toBeNull();
    expect(parseStoredLocale(['en'])).toBeNull();
    expect(parseStoredLocale(Object.create(null))).toBeNull();
  });
});

describe('resolveLocale', () => {
  it('prefers a valid stored preference over the OS locale', () => {
    expect(resolveLocale('en-US', 'ar')).toEqual({
      locale: 'ar',
      dir: 'rtl',
      source: 'stored',
    });
    expect(resolveLocale('ar-EG', 'en')).toEqual({
      locale: 'en',
      dir: 'ltr',
      source: 'stored',
    });
    expect(resolveLocale('fr-FR', 'en')).toEqual({
      locale: 'en',
      dir: 'ltr',
      source: 'stored',
    });
    expect(resolveLocale(null, 'en')).toEqual({
      locale: 'en',
      dir: 'ltr',
      source: 'stored',
    });
  });

  it('selects English when OS locale is English and no valid stored choice exists', () => {
    for (const tag of ['en', 'en-US', 'en-GB', 'en_EG', 'EN-us', '  en-AU  ']) {
      expect(resolveLocale(tag, undefined)).toEqual({
        locale: 'en',
        dir: 'ltr',
        source: 'os',
      });
    }
  });

  it('selects Arabic for Arabic, other, and absent OS locales when no valid stored choice exists', () => {
    for (const tag of ['ar', 'ar-EG', 'ar-SA', 'fr', 'fr-FR', 'de-DE', 'enx']) {
      expect(resolveLocale(tag, undefined)).toEqual({
        locale: 'ar',
        dir: 'rtl',
        source: 'os',
      });
    }
    for (const absent of [null, undefined, '', '  ']) {
      expect(resolveLocale(absent, null)).toEqual({
        locale: 'ar',
        dir: 'rtl',
        source: 'default',
      });
    }
  });

  it('falls back to OS locale when stored preference is unreadable', () => {
    const corrupted: unknown[] = [123, { locale: 'en' }, ['ar'], false, 'invalid'];
    for (const value of corrupted) {
      expect(resolveLocale('en-US', value)).toEqual({
        locale: 'en',
        dir: 'ltr',
        source: 'os',
      });
      expect(resolveLocale('ar-EG', value)).toEqual({
        locale: 'ar',
        dir: 'rtl',
        source: 'os',
      });
    }
  });

  it('never throws even on hostile inputs', () => {
    const hostile = {
      toString() {
        throw new Error('boom');
      },
    };
    expect(() => resolveLocale(hostile as unknown as string, hostile)).not.toThrow();
    expect(resolveLocale(hostile as unknown as string, hostile)).toEqual({
      locale: 'ar',
      dir: 'rtl',
      source: 'default',
    });
  });
});
