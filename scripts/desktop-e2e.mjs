import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { mkdir, readdir, readFile, unlink, rmdir, rm, realpath, rename, stat, writeFile } from 'node:fs/promises';
import { homedir, networkInterfaces } from 'node:os';
import { join, resolve } from 'node:path';
import { createServer } from 'node:net';
import { setTimeout as delay } from 'node:timers/promises';
import { remote } from 'webdriverio';

const binary = resolve(process.argv[2]);
const contents = await readFile(binary);
for (const marker of [
  'TAURI_WEBDRIVER_PORT',
  '/session/{session_id}/actions',
  'DUKKANA_E2E_SIMULATE_MOTION',
  'DUKKANA_E2E_OFFLINE_PROXY_PORT',
]) {
  assert(contents.includes(marker), `Test binary lacks test-only marker: ${marker}`);
}
const windows = process.platform === 'win32';
assert(windows || process.platform === 'darwin', 'Native desktop runner required');
const id = 'io.github.majedsiefalnasr.dukkana.e2e';
const directory = windows ? join(process.env.APPDATA, id) : join(homedir(), 'Library', 'Application Support', id);
const store = join(directory, 'preferences.json');
const database = join(directory, 'database');
const backups = join(directory, 'backups');
let testKeyCreated = false;
const osLocale = windows
  ? execFileSync('powershell.exe', ['-NoProfile', '-Command', '(Get-WinUserLanguageList)[0].LanguageTag'], {
      encoding: 'utf8',
    }).trim()
  : execFileSync('defaults', ['read', '-g', 'AppleLanguages'], { encoding: 'utf8' }).match(/\(\s*"?([^",\s]+)/)?.[1];
assert(osLocale, 'Could not read actual OS preferred language');
const expected = /^en(?:[-_]|$)/i.test(osLocale) ? 'en' : 'ar';
const other = expected === 'en' ? 'ar' : 'en';
const offline = process.argv.includes('--offline');
const expectedMotion = process.env.DUKKANA_E2E_EXPECT_REDUCED_MOTION;
assert(expectedMotion === undefined || ['true', 'false'].includes(expectedMotion));
function assertDisconnected() {
  // An operator must disconnect external interfaces; do not simulate webview network state.
  const external = Object.values(networkInterfaces())
    .flat()
    .filter((address) => !address.internal && !/^(169\.254\.|fe80:)/i.test(address.address));
  assert.equal(external.length, 0, 'Non-loopback network interfaces are still configured');
}
if (offline) assertDisconnected();
console.log(`OS preference: ${osLocale}; expected shell: ${expected}`);
// Refuse to overwrite even a previous test run's preferences.
await mkdir(directory);

async function portForTest() {
  const server = createServer();
  await new Promise((done, fail) => server.once('error', fail).listen(0, '127.0.0.1', done));
  const port = server.address().port;
  await new Promise((done) => server.close(done));
  return port;
}

async function withApp(check, simulation = {}) {
  const port = await portForTest();
  const env = { ...process.env, TAURI_WEBDRIVER_PORT: String(port) };
  delete env.DUKKANA_VERIFIED_AGE;
  delete env.DUKKANA_E2E_OFFLINE_PROXY_PORT;
  delete env.DUKKANA_E2E_SIMULATE_MOTION;
  const child = spawn(binary, [], { env: { ...env, ...simulation }, stdio: 'inherit' });
  const stopped = new Promise((done) => child.once('close', done));
  child.once('error', (error) => console.error(error));
  let browser;
  try {
    const deadline = Date.now() + 30_000;
    while (
      !(await fetch(`http://127.0.0.1:${port}/status`, { signal: AbortSignal.timeout(1000) })
        .then((r) => r.ok)
        .catch(() => false))
    ) {
      assert(child.exitCode === null && Date.now() < deadline, 'Embedded WebDriver did not start');
      await delay(200);
    }
    const sessionDeadline = Date.now() + 30_000;
    while (!browser) {
      try {
        browser = await remote({
          hostname: '127.0.0.1',
          port,
          path: '/',
          capabilities: { browserName: 'tauri' },
          logLevel: 'warn',
          connectionRetryCount: 0,
        });
      } catch (error) {
        const message = String(error?.message ?? error);
        if (
          child.exitCode === null &&
          Date.now() < sessionDeadline &&
          /no such window|No window could be found/i.test(message)
        ) {
          await delay(250);
          continue;
        }
        throw error;
      }
    }
    await browser.$('#app-shell').waitForDisplayed({ timeout: 30_000 });
    await check(browser, child, env);
  } finally {
    try {
      await browser?.deleteSession();
    } finally {
      if (child.exitCode === null) child.kill();
      await stopped;
    }
  }
}

async function localeIs(browser, locale) {
  const direction = locale === 'ar' ? 'rtl' : 'ltr';
  await browser.waitUntil(async () => (await browser.$('#app-shell').getAttribute('data-locale')) === locale);
  assert.equal(await browser.$('html').getAttribute('lang'), locale);
  assert.equal(await browser.$('html').getAttribute('dir'), direction);
  assert.equal(await browser.$('#app-shell').getAttribute('dir'), direction);
  assert.equal(await browser.$(`#lang-${locale}`).getAttribute('aria-pressed'), 'true');
  const sidebar = await browser.$('#shell-sidebar').getLocation('x');
  const content = await browser.$('#shell-content').getLocation('x');
  assert(direction === 'rtl' ? sidebar > content : sidebar < content, 'Sidebar mirrors with direction');
}

async function assertDigits(browser) {
  const sample = await browser.$('[data-testid="shell-number-sample"]');
  await sample.waitForDisplayed();
  const text = await sample.getText();
  assert.equal(text.replace(/[^0-9]/g, ''), '1234567890');
  assert(!/[\u0660-\u0669\u06f0-\u06f9]/u.test(text));
}

async function assertTransition(browser, reduced) {
  // Arm observation before the real WebDriver click; the new keyed view
  // may finish its entrance before the click command returns.
  await browser.execute(() => {
    const selector = '[data-testid="shell-transition"]';
    const previous = document.querySelector(selector);
    const samples = [];
    let started;
    const sample = () => {
      const node = document.querySelector(selector);
      if (!node || node === previous) return;
      started ??= performance.now();
      const style = getComputedStyle(node);
      samples.push({
        opacity: Number(style.opacity),
        x: style.transform === 'none' ? 0 : new DOMMatrixReadOnly(style.transform).m41,
        animations: node.getAnimations().filter((animation) => animation.pending || animation.playState === 'running')
          .length,
      });
    };
    const observer = new MutationObserver(sample);
    observer.observe(document.getElementById('shell-content'), { childList: true });
    window.transitionEvidence = { samples, done: false, visibleThroughout: document.visibilityState === 'visible' };
    const onVisibilityChange = () => {
      window.transitionEvidence.visibleThroughout = false;
    };
    document.addEventListener('visibilitychange', onVisibilityChange);
    const frame = () => {
      sample();
      if (started !== undefined && performance.now() - started >= 400) {
        observer.disconnect();
        document.removeEventListener('visibilitychange', onVisibilityChange);
        window.transitionEvidence.done = true;
      } else requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
  });
  await browser.$('#nav-status').click();
  try {
    await browser.waitUntil(() => browser.execute(() => window.transitionEvidence.done));
  } catch (error) {
    const diagnostics = await browser.execute(() => ({
      visibility: document.visibilityState,
      focus: document.hasFocus(),
      samples: window.transitionEvidence.samples.length,
      status: document.getElementById('nav-status').getAttribute('aria-current'),
    }));
    throw new Error(`Transition observation failed: ${JSON.stringify(diagnostics)}`, { cause: error });
  }
  const { samples, visibleThroughout } = await browser.execute(() => window.transitionEvidence);
  assert(visibleThroughout, 'Webview was not visible throughout the transition');
  assert(samples.length >= 2, 'Missing transition samples');
  const final = samples.at(-1);
  assert.equal(final.opacity, 1);
  assert.equal(final.x, 0);
  assert.equal(final.animations, 0);
  if (reduced) {
    assert(
      samples.every(({ opacity, x, animations }) => opacity === 1 && x === 0 && animations === 0),
      'Reduced motion produced visible motion or active animations',
    );
  } else {
    assert(
      samples.some(({ opacity }) => opacity < 1),
      'Normal motion did not change opacity',
    );
    assert(
      samples.some(({ x }) => x !== 0),
      'Normal motion did not translate the view',
    );
  }
  console.log(
    `Transition evidence: ${samples.length} samples, reduced=${reduced}, active animations=${Math.max(...samples.map(({ animations }) => animations))}`,
  );
}

async function assertSimulatedOffline() {
  const rejected = [];
  const proxy = createServer((socket) => {
    // A real native webview proxy, confined to loopback; never forward traffic.
    let request = '';
    socket.setTimeout(5000, () => socket.destroy());
    socket.on('error', () => socket.destroy());
    socket.on('data', (chunk) => {
      request += chunk;
      if (!request.includes('\r\n')) return;
      socket.removeAllListeners('data');
      socket.end('HTTP/1.1 502 Bad Gateway\r\nConnection: close\r\nContent-Length: 0\r\n\r\n', () => {
        rejected.push(request.split('\r\n')[0]);
      });
    });
  });
  await new Promise((done, fail) => proxy.once('error', fail).listen(0, '127.0.0.1', done));
  const simulation = { DUKKANA_E2E_OFFLINE_PROXY_PORT: String(proxy.address().port) };
  try {
    await withApp(async (browser) => {
      await localeIs(browser, expected);
      await browser.$(`#lang-${other}`).click();
      await localeIs(browser, other);
      await assertDigits(browser);
      await browser.waitUntil(
        async () =>
          (
            await readFile(store, 'utf8')
              .then(JSON.parse)
              .catch(() => ({}))
          ).locale === other,
      );
    }, simulation);
    await withApp(async (browser) => {
      await localeIs(browser, other);
      await browser.$('#nav-status').click();
      assert.equal(await browser.$('#nav-status').getAttribute('aria-current'), 'page');
      await assertDigits(browser);
      await browser.waitUntil(() =>
        browser.execute(() =>
          Array.from(document.fonts).some((font) => font.family === 'Cairo' && font.status === 'loaded'),
        ),
      );
      // Top-level navigation exercises the native network stack independently
      // of the app's existing CSP, which already denies cross-origin fetch.
      await browser.execute(() => {
        setTimeout(() => location.assign('https://dukkana-offline-probe.invalid/'), 100);
      });
      const deadline = Date.now() + 10_000;
      while (!rejected.some((line) => line.startsWith('CONNECT dukkana-offline-probe.invalid:443 '))) {
        assert(Date.now() < deadline, 'Native webview did not send the external probe to the rejecting proxy');
        await delay(100);
      }
      console.log('Simulated offline shell and restart passed; native external CONNECT rejected by loopback proxy');
    }, simulation);
  } finally {
    await new Promise((done) => proxy.close(done));
    await unlink(store).catch((error) => {
      if (error.code !== 'ENOENT') throw error;
    });
  }
}

async function cleanupTestKey() {
  if (testKeyCreated && !windows) {
    const account = await realpath(database);
    // Exact test-owned account. Never query or print the native secret.
    try {
      execFileSync('security', ['delete-generic-password', '-s', 'Dukkana.ProtectedDatabase.v1', '-a', account], {
        stdio: 'pipe',
      });
    } catch (error) {
      if (error.status !== 44) throw new Error('Could not remove test Keychain entry');
    }
  }
}

async function databaseState(browser, state) {
  await browser.waitUntil(
    async () =>
      (await browser.$('[data-testid="database-setup"]').getAttribute('data-state')) === state &&
      (await browser.$('[data-testid="database-setup"]').getAttribute('aria-busy')) === 'false',
    { timeout: 45000 },
  );
}

async function exerciseDatabaseSetup() {
  let confirmedId;
  let syntheticIdentity;
  let snapshot;
  await withApp(async (browser) => {
    await databaseState(browser, 'setup_required');
    await browser.$('[data-testid="restore-open"]').click();
    await browser.$('[data-testid="restore-key"]').setValue('invalid-test-input');
    await browser.$('[data-testid="restore-cancel"]').click();
    await browser.$('[data-testid="restore-open"]').click();
    assert.equal(await browser.$('[data-testid="restore-key"]').getValue(), '');
    await browser.$('[data-testid="restore-archive"]').setValue(join(directory, 'missing.age'));
    await browser.$('[data-testid="restore-key"]').setValue('invalid-test-input');
    await browser.$('[data-testid="restore-submit"]').click();
    await browser.$('[data-testid="restore-panel"] [role="alert"]').waitForDisplayed();
    assert.equal(await browser.$('[data-testid="restore-key"]').getValue(), '');
    await browser.$('[data-testid="restore-cancel"]').click();
    await databaseState(browser, 'setup_required');
    testKeyCreated = true;
    await browser.$('[data-testid="database-initialize"]').click();
    await databaseState(browser, 'confirmation_required');
    await browser.$('[data-testid="database-reveal"]').click();
    await browser.$('[data-testid="recovery-key"]').waitForDisplayed();
    assert(
      await browser.execute(() =>
        /^AGE-SECRET-KEY-PQ-1[QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7L]{58}$/.test(
          document.querySelector('[data-testid="recovery-key"]')?.textContent ?? '',
        ),
      ),
    );
    assert.equal(await browser.$('[data-testid="database-confirm"]').isEnabled(), false);
    await browser.$('[data-testid="database-hide"]').click();
    assert.equal(await browser.$('[data-testid="recovery-key"]').isExisting(), false);
    await browser.$('[data-testid="database-reveal"]').click();
    await browser.$('[data-testid="recovery-key"]').waitForDisplayed();
    await browser.$('#nav-status').click();
    await databaseState(browser, 'confirmation_required');
    assert.equal(await browser.$('[data-testid="recovery-key"]').isExisting(), false);
  });
  await withApp(async (browser) => {
    await databaseState(browser, 'confirmation_required');
    for (const locale of ['ar', 'en']) {
      await browser.$(`#lang-${locale}`).click();
      await localeIs(browser, locale);
      assert(
        await browser.execute(
          (lang) =>
            document
              .querySelector('[data-testid="database-setup"]')
              ?.textContent.includes(lang === 'ar' ? 'احفظ مفتاح استعادة البيانات' : 'Save your Data Recovery Key'),
          locale,
        ),
      );
    }
    await browser.$('[data-testid="database-reveal"]').click();
    await browser.$('[data-testid="recovery-key"]').waitForDisplayed();
    assert.equal(await browser.$('[data-testid="database-confirm"]').isEnabled(), false);
    // The entire app data directory and identity are disposable synthetic test data.
    syntheticIdentity = await browser.execute(() => document.querySelector('[data-testid="recovery-key"]').textContent);
    await browser.$('[data-testid="database-saved"]').click();
    await browser.$('[data-testid="database-confirm"]').click();
    await databaseState(browser, 'ready');
    confirmedId = await browser.$('[data-testid="database-setup"]').getAttribute('data-database-id');
    assert(/^[a-f0-9]{64}$/.test(confirmedId));
    assert.equal(await browser.$('[data-testid="recovery-key"]').isExisting(), false);
    await browser.$('[data-testid="backup-create"]').click();
    await browser.$('[data-testid="backup-created"] span').waitForDisplayed({ timeout: 45000 });
    snapshot = join(backups, await browser.$('[data-testid="backup-created"] span').getText());
    const automaticArchivePattern = /^dukkana-backup-automatic-\d{8}T\d{6}Z-[a-f0-9]{8}-[a-f0-9]{12}\.age$/;
    await browser.waitUntil(
      async () => (await browser.$('[data-testid="backup-automatic-retention"]').getText()) === '0 / 7',
      { timeout: 15000 },
    );
    assert.equal(await browser.$('[data-testid="backup-automatic-schedule"]').getText(), 'Due now');
    assert.equal(await browser.$('[data-testid="backup-automatic-last-success"]').getText(), 'None yet');
    const automaticTarget = join(backups, 'scheduled');
    await mkdir(automaticTarget);
    await browser.$('[data-testid="backup-target-input"]').setValue(automaticTarget);
    await browser.$('[data-testid="backup-inspect"]').click();
    await browser.waitUntil(
      async () =>
        (await browser.$('[data-testid="backup-panel"]').getAttribute('aria-busy')) === 'false' &&
        (await browser.$('[data-testid="backup-same-disk-warning"]').isDisplayed()),
      { timeout: 15000 },
    );
    assert.equal(await browser.$('[data-testid="backup-target-not-writable"]').isExisting(), false);
    await browser.$('[data-testid="backup-automatic-save-target"]').click();
    await browser.waitUntil(
      async () =>
        (await browser.$('[data-testid="backup-panel"]').getAttribute('aria-busy')) === 'false' &&
        (await browser.$('[data-testid="backup-automatic-target"] span').getText()).endsWith('scheduled'),
    );
    assert.equal(
      await browser.$('[data-testid="backup-automatic-notice"]').getText(),
      'Automatic Backup destination updated.',
    );
    assert.deepEqual(await readdir(automaticTarget), []);
    await browser.$('[data-testid="backup-automatic-run"]').click();
    await browser.waitUntil(
      async () =>
        (await browser.$('[data-testid="backup-panel"]').getAttribute('aria-busy')) === 'false' &&
        (await browser.$('[data-testid="backup-automatic-schedule"]').getText()) === 'Completed today',
      { timeout: 45000 },
    );
    assert.equal(await browser.$('[data-testid="backup-automatic-retention"]').getText(), '1 / 7');
    assert.notEqual(await browser.$('[data-testid="backup-automatic-last-success"]').getText(), 'None yet');
    assert.equal(await browser.$('[data-testid="backup-automatic-last-failure"]').isExisting(), false);
    const createdAutomatic = (await readdir(automaticTarget)).filter((name) => automaticArchivePattern.test(name));
    assert.equal(createdAutomatic.length, 1, 'Expected one automatic Backup archive in custom target');
    assert((await stat(join(automaticTarget, createdAutomatic[0]))).size > 0, 'Automatic Backup archive is empty');
    await browser.$('[data-testid="backup-automatic-run"]').click();
    await browser.waitUntil(
      async () =>
        (await browser.$('[data-testid="backup-panel"]').getAttribute('aria-busy')) === 'false' &&
        (await browser.$('[data-testid="backup-automatic-notice"]').isExisting()),
      { timeout: 45000 },
    );
    assert.equal(await browser.$('[data-testid="backup-automatic-notice"]').getText(), 'Completed today');
    assert.equal(await browser.$('[data-testid="backup-automatic-retention"]').getText(), '1 / 7');
    assert.deepEqual(
      (await readdir(automaticTarget)).filter((name) => automaticArchivePattern.test(name)),
      createdAutomatic,
    );
    await browser.$('[data-testid="backup-automatic-reset-target"]').click();
    await browser.waitUntil(
      async () =>
        (await browser.$('[data-testid="backup-panel"]').getAttribute('aria-busy')) === 'false' &&
        !(await browser.$('[data-testid="backup-automatic-reset-target"]').isExisting()) &&
        (await browser.$('[data-testid="backup-automatic-target"] span').getText()).endsWith('backups'),
    );
    assert.deepEqual(
      (await readdir(backups)).filter((name) => automaticArchivePattern.test(name)),
      [],
      'Default backup folder must not contain an automatic archive from the custom-target run',
    );
    await browser.$('[data-testid="restore-open"]').click();
    assert.equal(await browser.$('[data-testid="restore-submit"]').isEnabled(), false);
    await browser.$('[data-testid="restore-confirm"]').click();
    await browser.$('[data-testid="restore-archive"]').setValue(snapshot);
    await browser.$('[data-testid="restore-key"]').setValue(syntheticIdentity);
    await browser.$('[data-testid="restore-submit"]').click();
    await databaseState(browser, 'ready');
    assert.equal(await browser.$('[data-testid="restore-key"]').isExisting(), false);
    assert.equal(await browser.$('[data-testid="database-setup"]').getAttribute('data-database-id'), confirmedId);
  });
  await withApp(async (browser) => {
    await databaseState(browser, 'ready');
    assert.equal(await browser.$('[data-testid="database-setup"]').getAttribute('data-database-id'), confirmedId);
    await browser.$('[data-testid="recovery-key-redisplay"]').click();
    await browser.$('[data-testid="recovery-key-redisplay-result"]').waitForDisplayed();
    // A successful deferral removes the request button; a failed request keeps it for retry.
    assert.equal(await browser.$('[data-testid="recovery-key-redisplay"]').isExisting(), false);
    assert.equal(await browser.$('[data-testid="recovery-key"]').isExisting(), false);
    assert.equal(await browser.execute(() => document.body.textContent.includes('AGE-SECRET-KEY')), false);
  });
  console.log('Bundled helper setup, interrupted confirmation, and same-identity reopen passed');
  const file = join(database, 'protected.db');
  const preserved = join(database, 'protected.db.e2e-preserved');
  await rename(file, preserved);
  try {
    await withApp(async (browser) => {
      await databaseState(browser, 'recovery_required');
      for (const locale of ['ar', 'en']) {
        await browser.$(`#lang-${locale}`).click();
        await localeIs(browser, locale);
        assert(
          await browser.execute(
            (lang) =>
              document
                .querySelector('[data-testid="database-setup"]')
                ?.textContent.includes(lang === 'ar' ? 'ملف قاعدة البيانات مفقود' : 'The database file is missing'),
            locale,
          ),
        );
        assert.equal(await browser.$('[data-testid="recovery-key"]').isExisting(), false);
        await browser.$('[data-testid="restore-open"]').click();
        assert.equal(await browser.$('[data-testid="restore-submit"]').isEnabled(), false);
        assert(
          await browser.execute(
            (lang) =>
              document
                .querySelector('[data-testid="restore-panel"] [role="alert"]')
                ?.textContent.includes(
                  lang === 'ar' ? 'ليست نسخة أمان احتياطية موثقة' : 'not a verified Safety Backup',
                ),
            locale,
          ),
        );
        await browser.$('[data-testid="restore-confirm"]').click();
        await browser.$('[data-testid="restore-archive"]').setValue(snapshot);
        await browser.$('[data-testid="restore-key"]').setValue('invalid-test-input');
        await browser.$('[data-testid="restore-submit"]').click();
        await browser.waitUntil(
          async () => (await browser.$('[data-testid="restore-panel"]').getAttribute('aria-busy')) === 'false',
        );
        assert.equal(await browser.$('[data-testid="restore-key"]').getValue(), '');
        assert.equal((await browser.$$('[data-testid="restore-panel"] [role="alert"]')).length, 2);
        await browser.$('[data-testid="restore-cancel"]').click();
        await databaseState(browser, 'recovery_required');
      }
    });
  } finally {
    await rename(preserved, file);
  }
  console.log('Protected database setup, interruption, confirmation, reopen and recovery passed');
  // Reset only the explicitly created E2E database and its exact OS key entry.
  await cleanupTestKey();
  await rm(database, { recursive: true });
  testKeyCreated = false;
  await withApp(async (browser) => {
    await databaseState(browser, 'setup_required');
    await browser.$('[data-testid="restore-open"]').click();
    await browser.$('[data-testid="restore-archive"]').setValue(snapshot);
    await browser.$('[data-testid="restore-key"]').setValue(syntheticIdentity);
    testKeyCreated = true;
    await browser.$('[data-testid="restore-submit"]').click();
    await databaseState(browser, 'ready');
    assert.equal(await browser.$('[data-testid="restore-key"]').isExisting(), false);
    assert.equal(await browser.$('[data-testid="database-setup"]').getAttribute('data-database-id'), confirmedId);
    syntheticIdentity = undefined;
  });
  await withApp(async (browser) => {
    await databaseState(browser, 'ready');
    assert.equal(await browser.$('[data-testid="database-setup"]').getAttribute('data-database-id'), confirmedId);
  });
  console.log('Existing and first-launch Restore, explicit confirmation and protected-key reopen passed');
  await withApp(async (browser, primary, environment) => {
    await databaseState(browser, 'ready');
    const id = await browser.$('[data-testid="database-setup"]').getAttribute('data-database-id');
    assert(/^[a-f0-9]{64}$/.test(id));
    const state = () => browser.execute(() => window.__TAURI_INTERNALS__.invoke('e2e_window_state'));
    await browser.execute(() => window.__TAURI_INTERNALS__.invoke('e2e_minimize'));
    const minimizedBeforeLaunch = await browser.waitUntil(async () => (await state())[0]).catch(() => false);
    const secondary = spawn(binary, [], { env: environment, stdio: 'ignore' });
    const exited = new Promise((resolve, reject) => {
      secondary.once('error', reject);
      secondary.once('exit', (code) => resolve(code));
    });
    try {
      assert.equal(await Promise.race([exited, delay(10000).then(() => 'timeout')]), 0, 'Second instance did not exit');
      assert.equal(primary.exitCode, null);
      assert.equal(await browser.$('[data-testid="database-setup"]').getAttribute('data-database-id'), id);
      console.log('Second process exited and original database identity was preserved');
      assert(minimizedBeforeLaunch, 'Native window did not enter minimized state before duplicate launch');
      await browser.waitUntil(
        async () => {
          const [minimized, focused] = await state();
          return !minimized && focused;
        },
        { timeout: 10000 },
      );
    } finally {
      if (secondary.exitCode === null) secondary.kill();
      await exited;
    }
  });
}

try {
  if (process.argv.includes('--database-only')) {
    await exerciseDatabaseSetup();
  } else {
    await assertSimulatedOffline();
    for (const reduced of [true, false]) {
      await withApp(
        async (browser) => {
          await localeIs(browser, expected);
          assert.equal(await browser.execute(() => matchMedia('(prefers-reduced-motion: reduce)').matches), reduced);
          assert.equal(await browser.$('#app-shell').getAttribute('data-reduced-motion'), String(reduced));
          assert.equal(
            await browser.$('[data-testid="shell-transition"]').getAttribute('data-motion-reduced'),
            String(reduced),
          );
          await assertTransition(browser, reduced);
          console.log(`Simulated reduced motion: ${reduced}`);
        },
        { DUKKANA_E2E_SIMULATE_MOTION: String(reduced) },
      );
    }
    let serverAddress;
    await withApp(async (browser) => {
      await localeIs(browser, expected);
      await browser.$(`#lang-${other}`).click();
      await localeIs(browser, other);
      await browser.waitUntil(
        async () =>
          (
            await readFile(store, 'utf8')
              .then(JSON.parse)
              .catch(() => ({}))
          ).locale === other,
      );
      await assertDigits(browser);
      await browser.$(`#lang-${expected}`).click();
      await localeIs(browser, expected);
      await assertDigits(browser);
      const nativeReducedMotion = await browser.execute(() => matchMedia('(prefers-reduced-motion: reduce)').matches);
      if (expectedMotion !== undefined)
        assert.equal(String(nativeReducedMotion), expectedMotion, 'Native motion preference did not reach the webview');
      assert.equal(await browser.$('#app-shell').getAttribute('data-reduced-motion'), String(nativeReducedMotion));
      assert.equal(
        await browser.$('[data-testid="shell-transition"]').getAttribute('data-motion-reduced'),
        String(nativeReducedMotion),
      );
      await assertTransition(browser, nativeReducedMotion);
      const serverStatusText = () => browser.$('[data-testid="server-status"]').getText();
      await browser.waitUntil(async () => /127\.0\.0\.1:\d+/.test(await serverStatusText()));
      serverAddress = (await serverStatusText()).match(/127\.0\.0\.1:\d+/)[0];
      const response = await fetch(`http://${serverAddress}/health`, { signal: AbortSignal.timeout(2000) });
      assert.equal(response.status, 200);
      assert.deepEqual(await response.json(), { status: 'ok' });
      assert(
        (await serverStatusText()).includes(
          expected === 'ar' ? 'يعمل على هذا الجهاز فقط' : 'Running on this device only',
        ),
      );
      console.log(`Native webview reduced motion: ${nativeReducedMotion}`);
      await browser.$(`#lang-${other}`).click();
      await browser.waitUntil(async () =>
        (await serverStatusText()).includes(other === 'ar' ? 'يعمل على هذا الجهاز فقط' : 'Running on this device only'),
      );
      await browser.waitUntil(
        async () =>
          (
            await readFile(store, 'utf8')
              .then(JSON.parse)
              .catch(() => ({}))
          ).locale === other,
      );
    });
    await assert.rejects(
      () => fetch(`http://${serverAddress}/health`, { signal: AbortSignal.timeout(1000) }),
      'Embedded loopback server remained reachable after app exit',
    );
    await withApp((browser) => localeIs(browser, other));
    await writeFile(store, '{malformed');
    await withApp((browser) => localeIs(browser, expected));
    await exerciseDatabaseSetup();
    if (offline) assertDisconnected();
    console.log(
      'Native locale, mirroring, persistence, corrupt store, digits and native motion preference checks passed',
    );
    if (offline) console.log('Offline startup checks passed with external interfaces disconnected');
  }
} finally {
  await unlink(store).catch((error) => {
    if (error.code !== 'ENOENT') throw error;
  });
  await cleanupTestKey();
  await rm(database, { recursive: true, force: true });
  await rm(backups, { recursive: true, force: true });
  await rmdir(directory);
}
