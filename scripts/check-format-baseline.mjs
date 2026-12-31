import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const base = process.argv[2];
if (!base) throw new Error('Usage: node scripts/check-format-baseline.mjs <base-ref>');

const previous = JSON.parse(
  execFileSync('git', ['show', `${base}:scripts/format-baseline.json`], { encoding: 'utf8' }),
);
const current = JSON.parse(readFileSync('scripts/format-baseline.json', 'utf8'));
const added = Object.keys(current).filter((file) => !Object.hasOwn(previous, file));
const changed = Object.keys(current).filter(
  (file) => Object.hasOwn(previous, file) && previous[file] !== current[file],
);

if (added.length || changed.length) {
  for (const file of added) console.error(`New formatting exemption: ${file}`);
  for (const file of changed) console.error(`Changed formatting exemption: ${file}`);
  process.exitCode = 1;
}
