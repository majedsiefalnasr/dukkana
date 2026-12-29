import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { validateFullReport } from './measure-report.mjs';

const binary = resolve(process.argv[2]);
// These literals belong to the pinned driver 2.0.0 (lib.rs and server/router.rs).
const contents = await readFile(binary);
for (const marker of ['TAURI_WEBDRIVER_PORT', '/session/{session_id}/actions']) {
  assert(!contents.includes(marker), `Release contains embedded driver marker: ${marker}`);
}
const graphArgs = ['tree', '--locked', '--manifest-path', 'src-tauri/Cargo.toml', '--edges', 'normal', '--features'];
const graph = (features) => execFileSync('cargo', [...graphArgs, features], { encoding: 'utf8' });
assert(!graph('tauri/custom-protocol').includes('tauri-plugin-wdio-webdriver'), 'Release dependency graph includes driver');
assert(graph('tauri/custom-protocol,desktop-e2e').includes('tauri-plugin-wdio-webdriver v2.0.0'), 'Positive control lacks pinned driver');
execFileSync(process.execPath, ['scripts/run-measure.mjs', binary], { stdio: 'inherit' });
const { reports } = JSON.parse(await readFile('measure-run.json', 'utf8'));
assert.equal(reports.length, 1);
const [report] = reports;
assert.deepEqual(validateFullReport(report), [], 'Incomplete native measurement');
assert.equal(report.buildProfile, 'release');
assert.equal(report.platform, process.platform === 'win32' ? 'windows' : 'macos');
assert.equal(report.architecture, process.arch === 'arm64' ? 'aarch64' : 'x86_64');
console.log('Release marker and native measurement labels verified');
