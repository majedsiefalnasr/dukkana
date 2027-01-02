import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { validateFullReport } from './measure-report.mjs';

const binary = resolve(process.argv[2]);
// Pinned driver 2.0.0 markers and the test-only simulation environment variables.
const contents = await readFile(binary);
for (const marker of [
  'TAURI_WEBDRIVER_PORT',
  '/session/{session_id}/actions',
  'DUKKANA_E2E_SIMULATE_MOTION',
  'DUKKANA_E2E_OFFLINE_PROXY_PORT',
  'DUKKANA_VERIFIED_AGE',
  'e2e_minimize',
  'e2e_window_state',
]) {
  assert(!contents.includes(marker), `Release contains test-only marker: ${marker}`);
}
const graphArgs = ['tree', '--locked', '--manifest-path', 'src-tauri/Cargo.toml', '--edges', 'normal', '--features'];
const graph = (features) => execFileSync('cargo', [...graphArgs, features], { encoding: 'utf8' });
assert(
  !graph('tauri/custom-protocol').includes('tauri-plugin-wdio-webdriver'),
  'Release dependency graph includes driver',
);
assert(
  graph('tauri/custom-protocol,desktop-e2e').includes('tauri-plugin-wdio-webdriver v2.0.0'),
  'Positive control lacks pinned driver',
);
console.log('Release excludes test-only markers and driver dependency');
execFileSync(process.execPath, ['scripts/run-measure.mjs', binary], { stdio: 'inherit' });
const { reports } = JSON.parse(await readFile('measure-run.json', 'utf8'));
assert.equal(reports.length, 1);
const [report] = reports;
assert.deepEqual(validateFullReport(report), [], 'Incomplete native measurement');
assert.equal(report.buildProfile, 'release');
assert.equal(report.platform, process.platform === 'win32' ? 'windows' : 'macos');
assert.equal(report.architecture, process.arch === 'arm64' ? 'aarch64' : 'x86_64');
console.log('Native measurement labels verified');
