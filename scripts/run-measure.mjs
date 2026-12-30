import { spawn } from 'node:child_process';
import { mkdtemp, readFile, rename, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir, uptime } from 'node:os';
import { join, resolve } from 'node:path';
import { isDeepStrictEqual, parseArgs } from 'node:util';
import { summarizeStartup, validateReport } from './measure-report.mjs';

const USAGE = `Usage: node scripts/run-measure.mjs <app executable> [options]
  --launches <1|10>    Completed launches. Only ten consecutive runs give an average (default 1)
  --resume             Continue a saved run with the same executable, options and output
  --first-after-boot   Add one launch before them. Use it only if the app has not run since boot
  --idle-ms <n>        Shorter idle for a quick check; the report records it
  --out <path>         Result file (default measure-run.json)`;

const READY_SIGNAL = 'DUKKANA_MEASURE_READY';
const FIRST_FAILED = 'You cannot repeat the first launch after boot. Use a new --out without --first-after-boot.';
// Longer than the app's own two 60 second limits, so its message arrives first.
const LAUNCH_LIMIT_MS = 150_000;

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: {
    launches: { type: 'string', default: '1' },
    resume: { type: 'boolean', default: false },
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
  const sample = { readinessMs, report };
  const problems = sampleProblems(sample);
  if (problems.length > 0) throw new Error(`Invalid report:\n  ${problems.join('\n  ')}`);
  return sample;
}

function sampleProblems(sample) {
  const report = sample?.report;
  const problems = validateReport(report);
  if (!Number.isFinite(sample?.readinessMs) || sample.readinessMs < 0) problems.push('Invalid process startup time');
  if (report?.memory?.idleMs < Number(values['idle-ms'])) problems.push('Idle period shorter than requested');
  if (!report?.motion?.visibleThroughout) problems.push('The webview was hidden');
  if (!report?.motion?.count) problems.push('No motion intervals');
  return problems;
}

const output = resolve(values.out);
const checkpoint = `${output}.partial`;
const target = Number(values.launches);
const json = (data) => `${JSON.stringify(data, null, 2)}\n`;

// Replace in place only after the entire new version is on disk.
async function save(path, data) {
  const next = `${path}.${process.pid}.tmp`;
  await writeFile(next, json(data), { flag: 'wx' });
  await rename(next, path);
}

async function loadRun() {
  const { size, mtimeMs } = await stat(executable);
  const options = {
    executable: resolve(executable), size, mtimeMs, target,
    idleMs: Number(values['idle-ms']), firstAfterBoot: values['first-after-boot'],
  };
  if (values.resume) {
    const saved = JSON.parse(await readFile(checkpoint, 'utf8'));
    if (!isDeepStrictEqual(saved.options, options)) {
      throw new Error('Checkpoint does not match this executable or these options. Choose another --out to start fresh.');
    }
    const { attempts, first, samples, consecutiveStart, systemUptimeSeconds } = saved;
    if (options.firstAfterBoot && attempts > 0 && !first) throw new Error(FIRST_FAILED);
    if (saved.schemaVersion !== 1 || !Array.isArray(samples) || samples.length > target ||
        !Number.isSafeInteger(attempts) || attempts < samples.length + Number(first !== null) ||
        !Number.isSafeInteger(consecutiveStart) || consecutiveStart < 0 || consecutiveStart > samples.length ||
        !Number.isSafeInteger(systemUptimeSeconds) || systemUptimeSeconds < 0 ||
        (first !== null && (!options.firstAfterBoot || sampleProblems(first).length)) ||
        samples.some((sample) => sampleProblems(sample).length)) {
      throw new Error(`Invalid checkpoint: ${checkpoint}`);
    }
    return saved;
  }
  const state = {
    schemaVersion: 1,
    options,
    systemUptimeSeconds: Math.round(uptime()),
    attempts: 0,
    consecutiveStart: 0,
    first: null,
    samples: [],
  };
  await writeFile(checkpoint, json(state), { flag: 'wx' });
  return state;
}

const directory = await mkdtemp(join(tmpdir(), 'dukkana-measure-'));
let state;
try {
  state = await loadRun();
  // A resumed batch cannot establish continuity with earlier launches.
  if (state.samples.length < target) state.consecutiveStart = state.samples.length;
  while (state.samples.length < target) {
    const nextAttempt = { ...state, attempts: state.attempts + 1 };
    await save(checkpoint, nextAttempt);
    state = nextAttempt;
    const sample = await launch(directory);
    const nextState = values['first-after-boot'] && !state.first
      ? { ...state, first: sample }
      : { ...state, samples: [...state.samples, sample] };
    await save(checkpoint, nextState);
    state = nextState;
    console.log(`Ready ${sample.readinessMs.toFixed(0)} ms after process start`);
  }

  const completedLaunchesMs = state.samples.map(({ readinessMs }) => readinessMs);
  const startup = summarizeStartup({
    firstAfterBootMs: state.first?.readinessMs ?? null,
    consecutiveMs: completedLaunchesMs.slice(state.consecutiveStart),
  });
  await save(output, {
    schemaVersion: 1,
    attempts: state.attempts,
    startup: { ...startup, completedLaunchesMs },
    systemUptimeSeconds: state.systemUptimeSeconds,
    firstLaunchReport: state.first?.report ?? null,
    reports: state.samples.map(({ report }) => report),
  });
  await rm(checkpoint);
  console.log(`Measurement run: ${output}`);
  if (state.consecutiveStart > 0) {
    console.log('Completed samples were not consecutive. No ten-launch average was recorded.');
  }
} catch (error) {
  if (error.code === 'EEXIST' && error.path === checkpoint) {
    console.error(`Checkpoint exists: ${checkpoint}. Use --resume or choose a different --out.`);
  } else {
    console.error(error.message);
  }
  if (state) {
    console.error(`${state.samples.length}/${target} samples completed. Attempts: ${state.attempts}.`);
    if (values['first-after-boot'] && state.attempts > 0 && !state.first) console.error(FIRST_FAILED);
    else console.error(`Run the same command with --resume to continue from ${checkpoint}`);
  }
  process.exitCode = 1;
} finally {
  await rm(directory, { recursive: true, force: true });
}
