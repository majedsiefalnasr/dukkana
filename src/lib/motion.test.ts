import { describe, expect, it } from 'vitest';
import { getShellTransitionConfig } from './motion';

const ALLOWED_ANIMATED_KEYS = new Set(['opacity', 'x', 'y', 'scale']);

describe('getShellTransitionConfig', () => {
  it('animates only transform and opacity when reduce motion is inactive', () => {
    for (const dir of ['rtl', 'ltr'] as const) {
      const config = getShellTransitionConfig(false, dir);
      const animatedKeys = new Set([
        ...Object.keys(config.initial),
        ...Object.keys(config.animate),
      ]);

      expect(animatedKeys.size).toBeGreaterThan(0);
      for (const key of animatedKeys) {
        expect(ALLOWED_ANIMATED_KEYS.has(key)).toBe(true);
      }
      expect(config.initial.opacity).toBeLessThan(1);
      expect(config.animate.opacity).toBe(1);
      expect(config.transition.duration).toBeGreaterThan(0);
    }
  });

  it('mirrors horizontal transform offset according to text direction', () => {
    const rtl = getShellTransitionConfig(false, 'rtl');
    const ltr = getShellTransitionConfig(false, 'ltr');

    expect(rtl.initial.x).toBeGreaterThan(0);
    expect(ltr.initial.x).toBeLessThan(0);
    expect(rtl.animate.x).toBe(0);
    expect(ltr.animate.x).toBe(0);
  });

  it('removes movement and duration when OS reduce motion is active', () => {
    for (const dir of ['rtl', 'ltr'] as const) {
      const config = getShellTransitionConfig(true, dir);

      expect(config.initial).toEqual({ opacity: 1, x: 0 });
      expect(config.animate).toEqual({ opacity: 1, x: 0 });
      expect(config.transition.duration).toBe(0);
    }
  });
});
