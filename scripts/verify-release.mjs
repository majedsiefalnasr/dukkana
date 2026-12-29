import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';

const binary = resolve(process.argv[2]);
// The embedded server reads this environment variable. Check the shipped binary,
// not just Cargo feature declarations or a debug executable.
assert(!(await readFile(binary)).includes('TAURI_WEBDRIVER_PORT'), 'Release contains embedded driver marker');
execFileSync(process.execPath, ['scripts/run-measure.mjs', binary], { stdio: 'inherit' });
const { reports } = JSON.parse(await readFile('measure-run.json', 'utf8'));
assert.equal(reports.length, 1);
const [report] = reports;
assert.equal(report.buildProfile, 'release');
assert.equal(report.platform, process.platform === 'win32' ? 'windows' : 'macos');
assert.equal(report.architecture, process.arch === 'arm64' ? 'aarch64' : 'x86_64');
console.log('Release marker and native measurement labels verified');
