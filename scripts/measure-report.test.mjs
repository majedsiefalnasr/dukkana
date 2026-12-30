import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { summarizeStartup, validateReport, validateFullReport } from './measure-report.mjs';

function windowsReport(overrides = {}) {
  return {
    schemaVersion: 1,
    appVersion: '0.1.0',
    platform: 'windows',
    architecture: 'x86_64',
    osVersion: '10.0.19045',
    timestamp: '2026-12-29T20:00:00.000Z',
    buildProfile: 'release',
    startup: { readinessMs: 812.4, measuredFrom: 'app_main' },
    memory: {
      metric: 'private_working_set',
      status: 'measured',
      bytes: 123456789,
      processCount: 7,
      reason: null,
      idleMs: 30001,
      requiredIdleMs: 30000,
      idleRequirementMet: true,
    },
    motion: {
      scenario: 'shell-view-toggle-v1',
      valueKind: 'requestAnimationFrame callback intervals',
      isDisplayedFrameTime: false,
      note: 'Callback intervals approximate smoothness. They are not displayed-frame times.',
      count: 360,
      discardedCount: 0,
      shareAtOrBelow20Ms: 0.99,
      maxIntervalMs: 33.4,
      p50IntervalMs: 16.7,
      p95IntervalMs: 17.1,
      p99IntervalMs: 33.4,
      targetMet: true,
      reduceMotion: false,
      visibleThroughout: true,
    },
    ...overrides,
  };
}

function macReport(memory = {}) {
  return windowsReport({
    platform: 'macos',
    architecture: 'aarch64',
    memory: {
      metric: 'physical_footprint',
      status: 'unavailable',
      bytes: null,
      reason: 'No public API',
      idleMs: 30001,
      requiredIdleMs: 30000,
      idleRequirementMet: true,
      ...memory,
    },
  });
}

describe('validateFullReport', () => {
  it('requires complete evidence, not performance targets', () => {
    const report = windowsReport();
    expect(validateFullReport(report)).toEqual([]);
    expect(validateFullReport(macReport())).toEqual([]);
    expect(validateFullReport(macReport({ idleMs: 500, idleRequirementMet: false })).join()).toContain('memory.idle');
    expect(validateFullReport(windowsReport({ motion: { ...report.motion, visibleThroughout: false } })).join()).toContain('motion.visibleThroughout');
    expect(validateFullReport(windowsReport({ motion: { ...report.motion, count: 0 } })).join()).toContain('motion.count');
    expect(validateFullReport(windowsReport({ memory: { ...report.memory, status: 'unavailable', reason: 'failed', bytes: null } })).join()).toContain('memory.status');
    expect(validateFullReport(windowsReport({ motion: { ...report.motion, targetMet: false, shareAtOrBelow20Ms: 0.5 } }))).toEqual([]);
  });
});

describe('validateReport', () => {
  it('accepts a measured Windows report and an unavailable macOS report', () => {
    expect(validateReport(windowsReport())).toEqual([]);
    expect(validateReport(macReport())).toEqual([]);
  });

  it('names each missing or malformed field', () => {
    const { osVersion: _removed, ...report } = windowsReport({ timestamp: 'yesterday' });
    const problems = validateReport(report).join('\n');

    expect(problems).toContain('osVersion');
    expect(problems).toContain('timestamp');
    expect(validateReport(null)).not.toEqual([]);
    expect(validateReport({}).join('\n')).toContain('motion');
  });

  it('rejects a memory metric that belongs to the other platform', () => {
    const report = macReport({ metric: 'private_working_set' });
    expect(validateReport(report).join('\n')).toContain('memory.metric');
  });

  it('rejects unavailable memory without a reason or with a number', () => {
    expect(validateReport(macReport({ reason: '' })).join('\n')).toContain('memory.reason');
    expect(validateReport(macReport({ bytes: 1 })).join('\n')).toContain('memory.bytes');
  });

  it('rejects a short idle that claims to meet the 30 second requirement', () => {
    const report = macReport({ idleMs: 500 });
    expect(validateReport(report).join('\n')).toContain('memory.idleRequirementMet');
  });

  it('rejects motion values presented as displayed-frame times', () => {
    const { motion } = windowsReport();
    const report = windowsReport({ motion: { ...motion, isDisplayedFrameTime: true } });
    expect(validateReport(report).join('\n')).toContain('motion.isDisplayedFrameTime');
  });

  it('rejects results from any other motion scenario', () => {
    const { motion } = windowsReport();
    const report = windowsReport({ motion: { ...motion, scenario: 'something-else' } });
    expect(validateReport(report).join('\n')).toContain('motion.scenario');
  });

  it('rejects inconsistent reports', () => {
    const { memory, motion } = windowsReport();
    for (const [overrides, field] of [
      [{ platform: ['windows'] }, 'platform'],
      [{ memory: { ...memory, processCount: undefined } }, 'memory.processCount'],
      [{ memory: { ...memory, processCount: 2 } }, 'memory.processCount'],
      [{ platform: 'macos', memory: { ...memory, metric: 'physical_footprint' } }, 'memory.status'],
      [{ motion: { ...motion, count: 0 } }, 'motion.targetMet'],
      [{ motion: { ...motion, shareAtOrBelow20Ms: 1.1 } }, 'motion.shareAtOrBelow20Ms'],
      [{ motion: { ...motion, maxIntervalMs: null } }, 'motion.maxIntervalMs'],
      [{ motion: { ...motion, maxIntervalMs: 51 } }, 'motion.targetMet'],
      [{ motion: { ...motion, discardedCount: -1 } }, 'motion.discardedCount'],
    ]) {
      expect(validateReport(windowsReport(overrides)).join('\n')).toContain(field);
    }
  });

  it('accepts slow results because it does not enforce performance', () => {
    const { motion } = windowsReport();
    const report = windowsReport({
      startup: { readinessMs: 45000, measuredFrom: 'app_main' },
      motion: { ...motion, shareAtOrBelow20Ms: 0.1, maxIntervalMs: 900, targetMet: false },
    });
    expect(validateReport(report)).toEqual([]);
  });
});

// The stand-in executable uses a POSIX shebang. It never starts a GUI.
describe.skipIf(process.platform === 'win32')('measurement runner', () => {
  function fixture({ onTestFinished }, { failOn = 2, report = macReport(), launches = 10 } = {}) {
    const dir = mkdtempSync(join(tmpdir(), 'measure-test-'));
    onTestFinished(() => rmSync(dir, { recursive: true, force: true }));
    const app = join(dir, 'app.cjs');
    const out = join(dir, 'result.json');
    writeFileSync(app, `#!/usr/bin/env node
const fs = require('node:fs');
const counter = __filename + '.count';
const attempt = fs.existsSync(counter) ? Number(fs.readFileSync(counter)) + 1 : 1;
fs.writeFileSync(counter, String(attempt));
if (attempt === ${failOn}) {
  console.error('No animation frame arrived within one second (readiness; visibility=hidden; focus=false)');
  process.exit(1);
}
console.log('DUKKANA_MEASURE_READY');
const report = ${JSON.stringify(report)};
if (attempt !== 1) report.startup.readinessMs = attempt;
fs.writeFileSync(process.argv[process.argv.indexOf('--measure-out') + 1], JSON.stringify(report));
`, { mode: 0o755 });
    const runner = join(import.meta.dirname, 'run-measure.mjs');
    const args = [runner, app, '--out', out];
    if (launches !== 1) args.push('--launches', String(launches));
    return {
      app,
      out,
      run: (...extra) => spawnSync(process.execPath, [...args, ...extra], { encoding: 'utf8' }),
      checkpoint: () => JSON.parse(readFileSync(`${out}.partial`, 'utf8')),
      result: () => JSON.parse(readFileSync(out, 'utf8')),
    };
  }

  it('still writes a single full report by default and leaves it intact on later failure', (context) => {
    const { run, result, checkpoint } = fixture(context, { launches: 1 });
    expect(run().status).toBe(0);
    const previous = result();
    expect(previous.reports).toEqual([macReport()]);
    expect(previous.startup.averageOfTenLaunches.status).toBe('not_measured');
    expect(run().status).toBe(1);
    expect(result()).toEqual(previous);
    expect(checkpoint()).toMatchObject({ attempts: 1, samples: [] });
  });

  it('keeps a validated sample when the next launch is hidden', (context) => {
    const { run, checkpoint } = fixture(context);
    const result = run();
    expect(result.status).toBe(1);
    expect(result.stdout).toContain('ms after process start');
    expect(result.stderr).toContain('visibility=hidden');
    expect(checkpoint()).toMatchObject({ attempts: 2, samples: [{ readinessMs: expect.any(Number), report: macReport() }] });
    expect(result.stderr).toContain('1/10');
    expect(result.stderr).toContain('--resume');
  });

  it('resumes with only the nine missing samples and reports the gap', (context) => {
    const { run, checkpoint, result } = fixture(context);
    expect(run().status).toBe(1);
    const [first] = checkpoint().samples;
    const resumed = run('--resume');
    expect(resumed.status, resumed.stderr).toBe(0);
    const { attempts, reports, startup } = result();
    expect(attempts).toBe(11);
    expect(reports.map((r) => r.startup.readinessMs)).toEqual([812.4, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    expect(startup.completedLaunchesMs[0]).toBe(first.readinessMs);
    expect(startup.completedLaunchesMs).toHaveLength(10);
    expect(startup.consecutiveLaunchesMs).toEqual(startup.completedLaunchesMs.slice(1));
    expect(startup.averageOfTenLaunches).toEqual({ status: 'not_measured', readinessMs: null });
    expect(resumed.stdout).toContain('not consecutive');
    expect(() => checkpoint()).toThrow(/ENOENT/);
  });

  it('refuses to overwrite a partial run or resume it with different settings or a rebuilt app', (context) => {
    const { app, run, checkpoint } = fixture(context);
    expect(run().status).toBe(1);
    const saved = checkpoint();
    expect(run().stderr).toContain('--resume');
    expect(run('--resume', '--idle-ms', '0').stderr).toContain('does not match');
    expect(run('--resume', '--first-after-boot').stderr).toContain('does not match');
    writeFileSync(app, '\n', { flag: 'a' });
    expect(run('--resume').stderr).toContain('does not match');
    expect(checkpoint()).toEqual(saved);
  });

  it('resumes an initial first-after-boot checkpoint before a launch starts', (context) => {
    const { app, out, run, checkpoint } = fixture(context);
    const { size, mtimeMs } = statSync(app);
    writeFileSync(`${out}.partial`, JSON.stringify({
      schemaVersion: 1,
      options: { executable: app, size, mtimeMs, target: 10, idleMs: 30000, firstAfterBoot: true },
      systemUptimeSeconds: 1,
      attempts: 0,
      consecutiveStart: 0,
      first: null,
      samples: [],
    }));

    const resumed = run('--resume', '--first-after-boot');

    expect(resumed.status).toBe(1);
    expect(resumed.stderr).not.toContain('cannot repeat');
    expect(checkpoint()).toMatchObject({ attempts: 2, first: { readinessMs: expect.any(Number) } });
  });

  it('never repeats a failed first launch after boot', (context) => {
    const { run, checkpoint } = fixture(context, { failOn: 1 });
    const failed = run('--first-after-boot');
    expect(failed.status).toBe(1);
    expect(failed.stderr).toContain('cannot repeat');
    expect(run('--resume', '--first-after-boot').stderr).toContain('cannot repeat');
    expect(checkpoint()).toMatchObject({ attempts: 1, first: null, samples: [] });
  });

  it('preserves the first launch separately when all ten normal launches occur after resume', (context) => {
    const { run, checkpoint, result } = fixture(context);
    expect(run('--first-after-boot').status).toBe(1);
    const { first } = checkpoint();
    const resumed = run('--resume', '--first-after-boot');
    expect(resumed.status, resumed.stderr).toBe(0);
    const { attempts, firstLaunchReport, reports, startup } = result();
    expect(attempts).toBe(12);
    expect(firstLaunchReport).toEqual(first.report);
    expect(startup.firstLaunchAfterBoot.readinessMs).toBe(first.readinessMs);
    expect(reports).toHaveLength(10);
    expect(startup.consecutiveLaunchesMs).toHaveLength(10);
    expect(startup.averageOfTenLaunches.status).toBe('measured');
  });

  it('rechecks the stored reports and launch timings before adding samples', (context) => {
    const { out, run, checkpoint } = fixture(context);
    expect(run().status).toBe(1);
    const saved = checkpoint();
    for (const change of [
      { readinessMs: -1 },
      { report: macReport({ idleMs: 0, idleRequirementMet: false }) },
      { report: { ...macReport(), motion: { ...macReport().motion, visibleThroughout: false } } },
    ]) {
      const invalid = { ...saved, samples: [{ ...saved.samples[0], ...change }] };
      writeFileSync(`${out}.partial`, JSON.stringify(invalid));
      const resumed = run('--resume');
      expect(resumed.status).toBe(1);
      expect(resumed.stderr).toContain('Invalid checkpoint');
      expect(checkpoint()).toEqual(invalid);
    }
  });
});

describe('summarizeStartup', () => {
  const ten = [100, 200, 300, 400, 500, 600, 700, 800, 900, 1000];

  it('averages exactly ten consecutive launches', () => {
    expect(summarizeStartup({ firstAfterBootMs: null, consecutiveMs: ten })).toEqual({
      measuredFrom: 'process_spawn',
      firstLaunchAfterBoot: { status: 'not_measured', readinessMs: null },
      averageOfTenLaunches: { status: 'measured', readinessMs: 550 },
      consecutiveLaunchesMs: ten,
    });
  });

  it('keeps the first launch after boot out of the average', () => {
    expect(summarizeStartup({ firstAfterBootMs: 5000, consecutiveMs: ten })).toMatchObject({
      firstLaunchAfterBoot: { status: 'measured', readinessMs: 5000 },
      averageOfTenLaunches: { status: 'measured', readinessMs: 550 },
    });
  });

  it('does not present fewer launches as a ten-launch average', () => {
    expect(summarizeStartup({ firstAfterBootMs: null, consecutiveMs: [100] })).toMatchObject({
      averageOfTenLaunches: { status: 'not_measured', readinessMs: null },
    });
  });
});
