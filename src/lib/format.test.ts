import { describe, expect, it } from 'vitest';
import { formatNumber } from './format';

describe('formatNumber', () => {
  it('uses Latin digits in both Arabic and English locales', () => {
    expect(formatNumber(1234567890, 'ar')).toMatch(/^[0-9,.\s\u00A0\u200E\u200F]+$/);
    expect(formatNumber(1234567890, 'en')).toMatch(/^[0-9,.\s]+$/);
    expect(formatNumber(1234567890, 'ar')).not.toMatch(/[\u0660-\u0669]/);
    expect(formatNumber(0, 'ar')).toBe('0');
    expect(formatNumber(0, 'en')).toBe('0');
  });
});
