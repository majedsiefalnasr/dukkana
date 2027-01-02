// Fetch and authenticate official age releases before execution or packaging.
//   node scripts/provision-age.mjs provision <new-directory>
//   node scripts/provision-age.mjs scan <same-directory> <log-file>
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { appendFileSync, existsSync, lstatSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const VERSION = 'v1.4.0';
const REVISION = '27282b6f4feedd127d810e21e119d1ca61fcbadb';
const GO_VERSION = 'go1.27.5';

// Archive and proof digests match the GitHub release assets. The executable digests were
// taken from archives that passed these digests and the Sigsum check below.
const TARGETS = {
  'win32-x64': {
    goos: 'windows',
    goarch: 'amd64',
    archive: `age-${VERSION}-windows-amd64.zip`,
    archiveHash: '127128b0b996b289f83515cf623665c720260cbfbb3546fbf5954e5f50b7b45f',
    proofHash: 'b126e9c46afc129590843203abe6774d81a4e973fc4d46bc835a1b00f6a68737',
    commands: [
      { name: 'age', sha256: '9524968f96e3295ff5366c722aa60270e6833f3e4f6886660558fba34fc377a7' },
      { name: 'age-keygen', sha256: '79a2c0a7be8146525a883ce1e2614289f158bc33607e4d5d7f9b4cad6056ef43' },
    ],
  },
  'darwin-arm64': {
    goos: 'darwin',
    goarch: 'arm64',
    archive: `age-${VERSION}-darwin-arm64.tar.gz`,
    archiveHash: '4df1e454ac5385da12332df159e74c1c834cd59aac80dc084d0dcac3a9ce4876',
    proofHash: 'c77a6a002b19c3858e1cd92358583823435c6992e2b9c6fe4179ab1edf51e917',
    commands: [
      { name: 'age', sha256: '07af3c9eb6db71ff3a59ab89a08fa7af08bd80bbf4d8295b1c5fe0a61de2dc81' },
      { name: 'age-keygen', sha256: '950cb06b5860ead929d6723d71e9aa126ff6a70f49ed3c7084a1e416dd78f152' },
    ],
  },
  'darwin-x64': {
    goos: 'darwin',
    goarch: 'amd64',
    archive: `age-${VERSION}-darwin-amd64.tar.gz`,
    archiveHash: '1e85787809b37cd1917f67029f47f47ee9c9940545beb1f60e08ee5feac3fade',
    proofHash: 'a434142dc9691ae604531e56bb00fb13d6abe86ff08dd69175856077a2d98ff6',
    commands: [
      { name: 'age', sha256: '25b244c6fca260dd487b6374b735cee50846462a2c8a9c15c476decd275bfca4' },
      { name: 'age-keygen', sha256: '04e7d38c1e22b31e8fb869c24e459bf2b73df09f4922cd7f6bb9a182be73113b' },
    ],
  },
};

// Release keys and policy from https://github.com/FiloSottile/age/blob/v1.4.0/SIGSUM.md
const SIGSUM_KEYS = `ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIM1WpnEswJLPzvXJDiswowy48U+G+G1kmgwUE2eaRHZG
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAz2WM5CyPLqiNjk7CLl4roDXwKhQ0QExXLebukZEZFS
`;
const SIGSUM_POLICY = 'sigsum-generic-2025-1';

// Module sums as recorded in sum.golang.org.
const SIGSUM_VERIFY = {
  module: 'sigsum.org/sigsum-go@v0.13.1',
  command: 'cmd/sigsum-verify',
  sum: 'h1:q3LCLow8dWmy2hivXhEwu2uNeCwigIbLMwS1+CD35Lo=',
};
const GOVULNCHECK = {
  module: 'golang.org/x/vuln@v1.11.0',
  command: 'cmd/govulncheck',
  sum: 'h1:iRXbH7VKDQgmgSut6EX60AYCaBK9i5DWWe7jpwj7QWw=',
};

const [action, directoryArgument, logArgument, scanTarget] = process.argv.slice(2);
const targetName = (action === 'provision' ? logArgument : scanTarget) || `${process.platform}-${process.arch}`;
const target = TARGETS[targetName];
if (!target) throw new Error(`No pinned age release for ${targetName}`);
const executable = (name) => (process.platform === 'win32' ? `${name}.exe` : name);
const targetExecutable = (name) => (target.goos === 'windows' ? `${name}.exe` : name);
if (!directoryArgument) throw new Error('An output directory is required');
const directory = resolve(directoryArgument);
const tools = join(directory, 'tools');
const binaries = target.commands.map(({ name, sha256 }) => ({
  name,
  path: join(directory, 'age', targetExecutable(name)),
  hash: sha256,
}));

// Ignore ambient Go settings that could skip checksum-database verification or change the toolchain.
const goEnvironment = {
  ...process.env,
  CGO_ENABLED: '0',
  GOBIN: tools,
  GOENV: 'off',
  GOFLAGS: '',
  GOINSECURE: '',
  GONOPROXY: '',
  GONOSUMDB: '',
  GOPRIVATE: '',
  GOPROXY: 'https://proxy.golang.org',
  GOSUMDB: 'sum.golang.org',
  GOTOOLCHAIN: 'local',
  GOWORK: 'off',
};

function run(command, args, options = {}) {
  const result = spawnSync(command, args, {
    cwd: directory,
    encoding: 'utf8',
    maxBuffer: 64 * 1024 * 1024,
    timeout: 5 * 60_000,
    ...options,
  });
  if (result.error) throw result.error;
  return result;
}

function runChecked(command, args, options) {
  const result = run(command, args, options);
  if (result.status !== 0) throw new Error(`${command} exited ${result.status}\n${result.stdout}${result.stderr}`);
  return result.stdout;
}

function requireHash(path, expected) {
  const actual = createHash('sha256').update(readFileSync(path)).digest('hex');
  if (actual !== expected) throw new Error(`SHA-256 mismatch for ${path}: expected ${expected}, got ${actual}`);
}

function installTool({ module, command, sum }) {
  const go = { env: goEnvironment };
  const version = runChecked('go', ['env', 'GOVERSION'], go).trim();
  if (version !== GO_VERSION) throw new Error(`Expected ${GO_VERSION}, got ${version}`);
  const downloaded = JSON.parse(runChecked('go', ['mod', 'download', '-json', module], go));
  if (downloaded.Sum !== sum) throw new Error(`Module sum mismatch for ${module}: ${downloaded.Sum}`);
  const [path, moduleVersion] = module.split('@');
  runChecked('go', ['install', `${path}/${command}@${moduleVersion}`], go);
  return downloaded.Dir;
}

function download(name, hash) {
  const path = join(directory, name);
  const url = `https://github.com/FiloSottile/age/releases/download/${VERSION}/${name}`;
  runChecked('curl', ['-q', '-fsSL', '--proto', '=https', '--retry', '3', '--max-time', '180', '-o', path, url]);
  requireHash(path, hash);
  return path;
}

// Reads metadata embedded in the file. It does not execute the binary.
function requireBuildInfo({ name, path }) {
  const info = runChecked('go', ['version', '-m', path], { env: goEnvironment });
  const fields = info.split(/\r?\n/).map((line) => line.trim().split(/\s+/).join(' '));
  for (const expected of [
    `path filippo.io/age/cmd/${name}`,
    `mod filippo.io/age ${VERSION}`,
    'build CGO_ENABLED=0',
    `build GOOS=${target.goos}`,
    `build GOARCH=${target.goarch}`,
    `build vcs.revision=${REVISION}`,
    'build vcs.modified=false',
  ]) {
    if (!fields.includes(expected)) throw new Error(`${name} build metadata lacks "${expected}"`);
  }
  return fields;
}

// Collect notices from modules identified by the authenticated binary metadata.
function dependencyNotices(fields) {
  const modules = new Map();
  for (const field of fields) {
    if (!field.startsWith('dep ')) continue;
    const [, name, version, sum] = field.split(' ');
    if (!sum?.startsWith('h1:')) throw new Error(`Missing module checksum: ${name}`);
    const module = `${name}@${version}`;
    if (modules.has(module) && modules.get(module) !== sum) throw new Error(`Conflicting checksums: ${module}`);
    modules.set(module, sum);
  }
  const notices = [];
  for (const [module, sum] of modules) {
    const downloaded = JSON.parse(runChecked('go', ['mod', 'download', '-json', module], { env: goEnvironment }));
    if (downloaded.Sum !== sum) throw new Error(`Module sum mismatch: ${module}`);
    notices.push(`\n--- ${module} ---\n`, readFileSync(join(downloaded.Dir, 'LICENSE'), 'utf8'));
    const patents = join(downloaded.Dir, 'PATENTS');
    if (existsSync(patents)) notices.push(readFileSync(patents, 'utf8'));
  }
  writeFileSync(join(directory, 'age', 'DEPENDENCY-NOTICES.txt'), notices.join('\n'), { flag: 'wx' });
}

function provision() {
  mkdirSync(directory); // Fails if it exists, so no earlier file can be picked up.
  mkdirSync(tools);
  const sigsumDir = installTool(SIGSUM_VERIFY);
  // sigsum-verify@v0.13.1 fails to load -P named policies on Windows because embed.FS rejects backslashes.
  const policy = join(sigsumDir, 'pkg', 'policy', 'builtin', `${SIGSUM_POLICY}.builtin-policy`);
  if (!lstatSync(policy).isFile()) throw new Error(`Sigsum policy file not found: ${policy}`);

  const archive = download(target.archive, target.archiveHash);
  const proof = download(`${target.archive}.proof`, target.proofHash);
  const keys = join(directory, 'age-sigsum-key.pub');
  writeFileSync(keys, SIGSUM_KEYS, { flag: 'wx' });
  runChecked(join(tools, executable('sigsum-verify')), ['-k', keys, '-p', policy, proof], {
    input: readFileSync(archive),
  });
  console.log(`Verified SHA-256 and Sigsum proof: ${target.archive}`);

  // Windows tar reads ZIP files. Git Bash puts a GNU tar that cannot in front of it.
  const tar = process.platform === 'win32' ? join(process.env.SystemRoot, 'System32', 'tar.exe') : '/usr/bin/tar';
  runChecked(tar, [
    '-xf',
    archive,
    '-C',
    directory,
    ...binaries.map(({ name }) => `age/${targetExecutable(name)}`),
    'age/LICENSE',
  ]);
  const fields = [];
  for (const binary of binaries) {
    if (!lstatSync(binary.path).isFile()) throw new Error(`${binary.path} is not a regular file`);
    requireHash(binary.path, binary.hash);
    fields.push(...requireBuildInfo(binary));
    console.log(`Verified executable: ${binary.name} ${binary.hash}`);
  }
  if (logArgument) dependencyNotices(fields);
  if (process.env.GITHUB_OUTPUT && !logArgument) appendFileSync(process.env.GITHUB_OUTPUT, `age=${binaries[0].path}\n`);
}

function scan(log) {
  installTool(GOVULNCHECK);
  const failures = [];
  for (const { name, path, hash } of binaries) {
    requireHash(path, hash);
    const result = run(join(tools, executable('govulncheck')), ['-mode=binary', '-show', 'verbose', path]);
    const title = `govulncheck ${name} ${VERSION} ${target.goos}/${target.goarch} (exit ${result.status})`;
    const report = `${result.stdout}${result.stderr}`;
    console.log(`${title}\n${report}`);
    appendFileSync(log, `${title}\n${report}\n`);

    // Imported-package and module findings exit 0, so surface them: exit 0 is not a clean bill.
    const start = report.lastIndexOf('Your code is affected by');
    const summary = report
      .slice(Math.max(start, 0))
      .trim()
      .replace(/\s*\r?\n\s*/g, ' ');
    if (start >= 0) console.log(`::warning title=${title}::${summary}`);
    if (process.env.GITHUB_STEP_SUMMARY) {
      appendFileSync(process.env.GITHUB_STEP_SUMMARY, `**${title}**\n\n${summary}\n\n`);
    }
    // Exit 3 means a vulnerable symbol is present. Any other non-zero exit means the scan did not finish.
    if (result.status !== 0) failures.push(title);
  }
  if (failures.length > 0) throw new Error(`Vulnerability scan failed: ${failures.join('; ')}`);
}

if (action === 'provision') provision();
else if (action === 'scan' && logArgument) scan(resolve(logArgument));
else throw new Error('Usage: provision-age.mjs provision <directory> | scan <directory> <log-file>');
