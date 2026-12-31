import { execFileSync } from 'node:child_process';
import { hash } from 'node:crypto';
import { lstatSync, readFileSync, writeFileSync } from 'node:fs';
import * as prettier from 'prettier';
import baseline from './format-baseline.json' with { type: 'json' };

const paths = execFileSync('git', ['ls-files', '-z', '--cached', '--others', '--exclude-standard'], {
  encoding: 'utf8',
});
for (const file of paths.split('\0')) {
  if (!file || !lstatSync(file, { throwIfNoEntry: false })?.isFile()) continue;
  const { ignored, inferredParser } = await prettier.getFileInfo(file, { ignorePath: '.prettierignore' });
  if (ignored || !inferredParser) continue;

  const text = readFileSync(file, 'utf8');
  const digest = hash('sha256', text.replaceAll('\r\n', '\n'));
  if (baseline[file] === digest) continue;

  const formatted = await prettier.format(text, { ...(await prettier.resolveConfig(file)), filepath: file });
  if (formatted.replaceAll('\r\n', '\n') === text.replaceAll('\r\n', '\n')) continue;
  console.log(file);
  if (process.argv[2] === '--write') writeFileSync(file, formatted);
  else process.exitCode = 1;
}
