import { describe, expect, it } from 'vitest';
import { summarizeCallbackIntervals } from './motion-statistics';

function repeat(value: number, times: number): number[] {
  return Array.from({ length: times }, () => value);
}

describe('summarizeCallbackIntervals', () => {
  it('never claims the target was met without any interval', () => {
    expect(summarizeCallbackIntervals([])).toEqual({
      count: 0,
      discardedCount: 0,
      shareAtOrBelow20Ms: null,
      maxIntervalMs: null,
      p50IntervalMs: null,
      p95IntervalMs: null,
      p99IntervalMs: null,
      targetMet: false,
    });
  });

  it('meets the target when every interval is fast', () => {
    expect(summarizeCallbackIntervals([16, 17, 16, 18])).toEqual({
      count: 4,
      discardedCount: 0,
      shareAtOrBelow20Ms: 1,
      maxIntervalMs: 18,
      p50IntervalMs: 16,
      p95IntervalMs: 18,
      p99IntervalMs: 18,
      targetMet: true,
    });
  });

  it('counts an interval of exactly 20 ms as fast', () => {
    expect(summarizeCallbackIntervals([20, 20])).toMatchObject({
      shareAtOrBelow20Ms: 1,
      targetMet: true,
    });
    expect(summarizeCallbackIntervals([20.01]).shareAtOrBelow20Ms).toBe(0);
  });

  it('meets the target at exactly 95% fast intervals and misses it just below', () => {
    expect(summarizeCallbackIntervals([...repeat(16, 19), 30])).toMatchObject({
      shareAtOrBelow20Ms: 0.95,
      targetMet: true,
    });
    expect(summarizeCallbackIntervals([...repeat(16, 949), ...repeat(30, 51)])).toMatchObject({
      shareAtOrBelow20Ms: 0.949,
      targetMet: false,
    });
  });

  it('tolerates a 50 ms interval but fails on a single spike above it', () => {
    expect(summarizeCallbackIntervals([...repeat(16, 99), 50])).toMatchObject({
      maxIntervalMs: 50,
      targetMet: true,
    });
    expect(summarizeCallbackIntervals([...repeat(16, 99), 50.1])).toMatchObject({
      shareAtOrBelow20Ms: 0.99,
      maxIntervalMs: 50.1,
      targetMet: false,
    });
  });

  it('discards impossible intervals and says how many', () => {
    expect(
      summarizeCallbackIntervals([16, Number.NaN, -1, Number.POSITIVE_INFINITY, 18]),
    ).toMatchObject({
      count: 2,
      discardedCount: 3,
      shareAtOrBelow20Ms: 1,
      maxIntervalMs: 18,
      targetMet: true,
    });
    expect(summarizeCallbackIntervals([Number.NaN])).toMatchObject({
      count: 0,
      discardedCount: 1,
      shareAtOrBelow20Ms: null,
      targetMet: false,
    });
  });

  it('reports percentiles from unsorted input without changing it', () => {
    const intervals = Array.from({ length: 100 }, (_, index) => 100 - index);

    expect(summarizeCallbackIntervals(intervals)).toMatchObject({
      p50IntervalMs: 50,
      p95IntervalMs: 95,
      p99IntervalMs: 99,
      maxIntervalMs: 100,
    });
    expect(intervals[0]).toBe(100);
  });
});
