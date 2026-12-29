import { spawn } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir, uptime } from 'node:os';
import { join, resolve } from 'node:path';
import { parseArgs } from 'node:util';
import { summarizeStartup, validateReport } from './measure-report.mjs';

const USAGE = `Usage: node scripts/run-measure.mjs <app executable> [options]
  --launches <1|10>    Consecutive launches; 10 gives the startup average (default 1)
  --first-after-boot   Add one launch before them. Use it only if the app has not run since boot
  --idle-ms <n>        Shorter idle for a quick check; the report records it
  --out <path>         Result file (default measure-run.json)`;

const READY_SIGNAL = 'DUKKANA_MEASURE_READY';
// Longer than the app's own two 60 second limits, so its message arrives first.
const LAUNCH_LIMIT_MS = 150_000;

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: {
    launches: { type: 'string', default: '1' },
    'first-after-boot': { type: 'boolean', default: false },
    'idle-ms': { type: 'string', default: '30000' },
    out: { type: 'string', default: 'measure-run.json' },
  },
});
const [executable] = positionals;
if (!executable || !['1', '10'].includes(values.launches) || !/^\d+$/.test(values['idle-ms'])) {
  console.error(USAGE);
  process.exit(2);
}

/** Runs the app once and returns its report with the time from spawn to the readiness signal. */
async function launch(directory) {
  const reportPath = join(directory, 'report.json');
  const args = ['--measure', '--measure-out', reportPath, '--idle-ms', values['idle-ms']];
  await rm(reportPath, { force: true });

  const readinessMs = await new Promise((done, fail) => {
    let readyAfterMs = null;
    let output = '';
    const startedAt = performance.now();
    const child = spawn(resolve(executable), args, { stdio: ['ignore', 'pipe', 'inherit'] });
    const timeoutMs = LAUNCH_LIMIT_MS + Number(values['idle-ms']);
    const timer = setTimeout(() => {
      child.kill('SIGKILL');
      child.stdout.destroy();
      fail(new Error(`Measurement launch timed out after ${timeoutMs} ms`));
    }, timeoutMs);
    child.stdout.on('data', (chunk) => {
      const receivedAt = performance.now();
      output += chunk;
      if (readyAfterMs === null && output.includes(READY_SIGNAL)) {
        readyAfterMs = receivedAt - startedAt;
      }
    });
    child.on('error', (error) => {
      clearTimeout(timer);
      child.stdout.destroy();
      fail(error);
    });
    child.on('close', (code, signal) => {
      clearTimeout(timer);
      if (code !== 0) fail(new Error(`The app exited with code ${code}, signal ${signal}`));
      else if (readyAfterMs === null) fail(new Error('The app never signalled readiness'));
      else done(readyAfterMs);
    });
  });

  const report = JSON.parse(await readFile(reportPath, 'utf8'));
  const problems = validateReport(report);
  if (problems.length > 0) throw new Error(`Invalid report:\n  ${problems.join('\n  ')}`);
  console.log(`Ready ${readinessMs.toFixed(0)} ms after process start`);
  return { readinessMs, report };
}

const uptimeSeconds = Math.round(uptime());
const directory = await mkdtemp(join(tmpdir(), 'dukkana-measure-'));
try {
  const first = values['first-after-boot'] ? await launch(directory) : null;
  const consecutive = [];
  for (let index = 0; index < Number(values.launches); index += 1) {
    consecutive.push(await launch(directory));
  }

  const result = {
    schemaVersion: 1,
    startup: summarizeStartup({
      firstAfterBootMs: first?.readinessMs ?? null,
      consecutiveMs: consecutive.map(({ readinessMs }) => readinessMs),
    }),
    // Lets a reader judge the operator's claim that the first launch followed a boot.
    systemUptimeSeconds: uptimeSeconds,
    firstLaunchReport: first?.report ?? null,
    reports: consecutive.map(({ report }) => report),
  };
  await writeFile(values.out, `${JSON.stringify(result, null, 2)}\n`);
  console.log(`Measurement run: ${resolve(values.out)}`);
} finally {
  await rm(directory, { recursive: true, force: true });
}
