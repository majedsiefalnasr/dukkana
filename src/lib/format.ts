import type { AppLocale } from './locale';

export function formatNumber(
  value: number,
  locale: AppLocale,
  options?: Intl.NumberFormatOptions,
): string {
  const tag = locale === 'ar' ? 'ar-u-nu-latn' : 'en-u-nu-latn';
  return new Intl.NumberFormat(tag, {
    useGrouping: false,
    ...options,
    numberingSystem: 'latn',
  }).format(value);
}
