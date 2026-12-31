// The contract is documented in docs/measurement-contract.md.

const LAUNCHES_IN_AVERAGE = 10;
const MEMORY_METRICS = { windows: 'private_working_set', macos: 'physical_footprint' };

const isText = (value) => typeof value === 'string' && value.trim() !== '';
const isAmount = (value) => Number.isFinite(value) && value >= 0;
const isBoolean = (value) => typeof value === 'boolean';
const isTimestamp = (value) =>
  isText(value) && /^\d{4}-\d{2}-\d{2}T.*Z$/.test(value) && !Number.isNaN(Date.parse(value));

/** Returns one message per contract problem. It never judges performance. */
export function validateReport(report) {
  const problems = [];
  const memory = report?.memory;
  const motion = report?.motion;
  const measured = memory?.status === 'measured';
  const check = (field, valid) => {
    if (!valid) problems.push(`${field} is missing or invalid`);
  };

  check('schemaVersion', report?.schemaVersion === 1);
  check('appVersion', isText(report?.appVersion));
  check('platform', ['windows', 'macos'].includes(report?.platform));
  check('architecture', ['x86_64', 'aarch64'].includes(report?.architecture));
  check('osVersion', isText(report?.osVersion));
  check('timestamp', isTimestamp(report?.timestamp));
  check('buildProfile', ['debug', 'release'].includes(report?.buildProfile));

  check('startup.readinessMs', isAmount(report?.startup?.readinessMs));
  check('startup.measuredFrom', report?.startup?.measuredFrom === 'app_main');

  check('memory.metric', isText(memory?.metric) && memory.metric === MEMORY_METRICS[report.platform]);
  check('memory.status', ['measured', 'unavailable', 'manual'].includes(memory?.status) && (!measured || report?.platform === 'windows'));
  if (measured) check('memory.processCount', Number.isInteger(memory.processCount) && memory.processCount >= 3);
  check('memory.bytes', measured ? isAmount(memory.bytes) && memory.bytes > 0 : memory?.bytes === null);
  check('memory.reason', measured ? memory.reason === null : isText(memory?.reason));
  check('memory.idleMs', isAmount(memory?.idleMs));
  check('memory.requiredIdleMs', memory?.requiredIdleMs === 30_000);
  check('memory.idleRequirementMet', memory?.idleRequirementMet === (memory?.idleMs >= 30_000));

  check('motion.scenario', motion?.scenario === 'shell-view-toggle-v1');
  check('motion.valueKind', motion?.valueKind === 'requestAnimationFrame callback intervals');
  check('motion.isDisplayedFrameTime', motion?.isDisplayedFrameTime === false);
  check('motion.note', isText(motion?.note));
  check('motion.count', Number.isInteger(motion?.count) && motion.count >= 0);
  check('motion.discardedCount', Number.isInteger(motion?.discardedCount) && motion.discardedCount >= 0);
  for (const field of [
    'shareAtOrBelow20Ms',
    'maxIntervalMs',
    'p50IntervalMs',
    'p95IntervalMs',
    'p99IntervalMs',
  ]) {
    check(`motion.${field}`, motion?.count === 0 ? motion[field] === null : isAmount(motion?.[field]));
  }
  check('motion.shareAtOrBelow20Ms', motion?.count === 0 || motion?.shareAtOrBelow20Ms <= 1);
  check('motion.targetMet', isBoolean(motion?.targetMet) && motion.targetMet === (motion.count > 0 && motion.shareAtOrBelow20Ms >= 0.95 && motion.maxIntervalMs <= 50));
  check('motion.reduceMotion', isBoolean(motion?.reduceMotion));
  check('motion.visibleThroughout', isBoolean(motion?.visibleThroughout));

  return problems;
}

/** Requires a completed native release sample, regardless of target attainment. */
export function validateFullReport(report) {
  const problems = validateReport(report);
  if (report?.memory?.idleRequirementMet !== true) problems.push('memory.idle requirement not met');
  if (report?.platform === 'windows' && report.memory?.status !== 'measured') problems.push('memory.status must be measured on Windows');
  if (report?.platform === 'macos' && report.memory?.status !== 'unavailable') problems.push('memory.status must be unavailable on macOS (manual figures are not native samples)');
  if (report?.motion?.visibleThroughout !== true) problems.push('motion.visibleThroughout must be true');
  if (!(report?.motion?.count > 0)) problems.push('motion.count must be positive');
  return problems;
}

/** Launch times run from process spawn to the readiness signal. */
export function summarizeStartup({ firstAfterBootMs, consecutiveMs }) {
  const total = consecutiveMs.reduce((sum, value) => sum + value, 0);
  const asResult = (readinessMs) => ({
    status: readinessMs === null ? 'not_measured' : 'measured',
    readinessMs,
  });

  return {
    measuredFrom: 'process_spawn',
    firstLaunchAfterBoot: asResult(firstAfterBootMs),
    averageOfTenLaunches: asResult(
      consecutiveMs.length === LAUNCHES_IN_AVERAGE ? total / LAUNCHES_IN_AVERAGE : null,
    ),
    consecutiveLaunchesMs: consecutiveMs,
  };
}
