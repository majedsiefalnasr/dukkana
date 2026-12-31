import { execFileSync } from 'node:child_process';
import { hash } from 'node:crypto';
import { lstatSync, readFileSync, writeFileSync } from 'node:fs';
import * as prettier from 'prettier';
import baseline from './format-baseline.json' with { type: 'json' };

const baselineRef = 'c29ad0044d27cddc8f313ba5dccad516172cb739';
const paths = execFileSync('git', ['ls-files', '-z', '--cached', '--others', '--exclude-standard'], {
  encoding: 'utf8',
});
for (const file of paths.split('\0')) {
  if (!file || !lstatSync(file, { throwIfNoEntry: false })?.isFile()) continue;
  const { ignored, inferredParser } = await prettier.getFileInfo(file, { ignorePath: '.prettierignore' });
  if (ignored || !inferredParser) continue;

  const text = readFileSync(file, 'utf8');
  const digest = hash('sha256', text.replaceAll('\r\n', '\n'));
  // Exempt only original content; a file edit must remove its baseline entry.
  if (
    baseline[file] &&
    baseline[file] === digest &&
    baseline[file] ===
      hash(
        'sha256',
        execFileSync('git', ['show', `${baselineRef}:${file}`])
          .toString()
          .replaceAll('\r\n', '\n'),
      )
  ) {
    continue;
  }

  const formatted = await prettier.format(text, { ...(await prettier.resolveConfig(file)), filepath: file });
  if (formatted.replaceAll('\r\n', '\n') === text.replaceAll('\r\n', '\n')) continue;
  console.log(file);
  if (process.argv[2] === '--write') writeFileSync(file, formatted);
  else process.exitCode = 1;
}
