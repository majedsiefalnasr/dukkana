// Create a fresh Tauri resource config from independently authenticated official releases.
import { execFileSync } from 'node:child_process';
import { lstatSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const [directoryArgument, mode = 'native', resourceRoot] = process.argv.slice(2);
if (mode === 'verify' && directoryArgument && resourceRoot) {
  const {
    bundle: { resources },
  } = JSON.parse(readFileSync(join(directoryArgument, 'tauri.age.conf.json'), 'utf8'));
  const digest = (path) => createHash('sha256').update(readFileSync(path)).digest('hex');
  for (const [source, relative] of Object.entries(resources)) {
    const packaged = join(resourceRoot, relative);
    if (!lstatSync(packaged).isFile() || digest(source) !== digest(packaged)) {
      throw new Error(`Bundled resource changed: ${relative}`);
    }
  }
  console.log('Packaged age resources match authenticated staging bytes and notices');
  process.exit(0);
}
if (!directoryArgument || !['native', 'universal'].includes(mode))
  throw new Error('Usage: bundle-age.mjs <new-directory> [native|universal]');
const directory = resolve(directoryArgument);
const native = `${process.platform}-${process.arch}`;
const targets = mode === 'universal' ? ['darwin-arm64', 'darwin-x64'] : [native];
if (targets.some((target) => !['darwin-arm64', 'darwin-x64', 'win32-x64'].includes(target)))
  throw new Error('Unsupported bundle target');
mkdirSync(directory);
const resources = {};
const provision = fileURLToPath(new URL('./provision-age.mjs', import.meta.url));
for (const target of targets) {
  const output = join(directory, target);
  execFileSync(process.execPath, [provision, 'provision', output, target], { stdio: 'inherit' });
  // Scan the authenticated executable bytes before packaging. Cross-architecture Go binary
  // scans inspect metadata, not executable code. A vulnerability scan failure blocks packaging.
  execFileSync(process.execPath, [provision, 'scan', output, join(directory, `${target}-scan.log`), target], {
    stdio: 'inherit',
  });
  for (const name of ['age', 'age-keygen', 'LICENSE', 'DEPENDENCY-NOTICES.txt']) {
    const file = target.startsWith('win32') && ['age', 'age-keygen'].includes(name) ? `${name}.exe` : name;
    resources[join(output, 'age', file)] = `age-tools/${target}/${file}`;
  }
}
writeFileSync(join(directory, 'tauri.age.conf.json'), JSON.stringify({ bundle: { resources } }, null, 2), {
  flag: 'wx',
});
