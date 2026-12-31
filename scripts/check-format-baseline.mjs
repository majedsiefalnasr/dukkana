import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const base = process.argv[2];
if (!base) throw new Error('Usage: node scripts/check-format-baseline.mjs <base-ref>');

const baselinePath = 'scripts/format-baseline.json';
const initialBase = '512aab9dc02e264f653172ac85bc996d0cbe326c';

function readBaseline(ref) {
  const entry = execFileSync('git', ['ls-tree', ref, '--', baselinePath], { encoding: 'utf8' });
  if (!entry) return undefined;
  return JSON.parse(execFileSync('git', ['show', `${ref}:${baselinePath}`], { encoding: 'utf8' }));
}

const previous = readBaseline(base) ?? readBaseline(initialBase);
if (!previous) throw new Error(`Cannot find ${baselinePath} at ${base} or ${initialBase}`);
const current = JSON.parse(readFileSync(baselinePath, 'utf8'));
const added = Object.keys(current).filter((file) => !Object.hasOwn(previous, file));
const changed = Object.keys(current).filter(
  (file) => Object.hasOwn(previous, file) && previous[file] !== current[file],
);

if (added.length || changed.length) {
  for (const file of added) console.error(`New formatting exemption: ${file}`);
  for (const file of changed) console.error(`Changed formatting exemption: ${file}`);
  process.exitCode = 1;
}
