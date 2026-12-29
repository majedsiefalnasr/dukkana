export interface CallbackIntervalSummary {
  count: number;
  discardedCount: number;
  shareAtOrBelow20Ms: number | null;
  maxIntervalMs: number | null;
  p50IntervalMs: number | null;
  p95IntervalMs: number | null;
  p99IntervalMs: number | null;
  targetMet: boolean;
}

/** Nearest-rank percentile, so every reported value is an interval that was observed. */
function percentile(sorted: readonly number[], rank: number): number | null {
  return sorted[Math.ceil(rank * sorted.length) - 1] ?? null;
}

export function summarizeCallbackIntervals(intervals: readonly number[]): CallbackIntervalSummary {
  const sorted = intervals
    .filter((interval) => Number.isFinite(interval) && interval >= 0)
    .sort((a, b) => a - b);
  const count = sorted.length;
  const share = count === 0 ? null : sorted.filter((interval) => interval <= 20).length / count;
  const max = sorted.at(-1) ?? null;

  return {
    count,
    discardedCount: intervals.length - count,
    shareAtOrBelow20Ms: share,
    maxIntervalMs: max,
    p50IntervalMs: percentile(sorted, 0.5),
    p95IntervalMs: percentile(sorted, 0.95),
    p99IntervalMs: percentile(sorted, 0.99),
    targetMet: share !== null && max !== null && share >= 0.95 && max <= 50,
  };
}
