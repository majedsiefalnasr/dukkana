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
