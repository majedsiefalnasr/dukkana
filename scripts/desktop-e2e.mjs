import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { mkdir, readFile, unlink, rmdir, writeFile } from 'node:fs/promises';
import { homedir, networkInterfaces } from 'node:os';
import { join, resolve } from 'node:path';
import { createServer } from 'node:net';
import { setTimeout as delay } from 'node:timers/promises';
import { remote } from 'webdriverio';

const binary = resolve(process.argv[2]);
assert((await readFile(binary)).includes('TAURI_WEBDRIVER_PORT'), 'Test binary lacks embedded driver marker');
const windows = process.platform === 'win32';
assert(windows || process.platform === 'darwin', 'Native desktop runner required');
const id = 'io.github.majedsiefalnasr.dukkana.e2e';
const directory = windows ? join(process.env.APPDATA, id) : join(homedir(), 'Library', 'Application Support', id);
const store = join(directory, 'preferences.json');
const osLocale = windows
  ? execFileSync('powershell.exe', ['-NoProfile', '-Command', '(Get-WinUserLanguageList)[0].LanguageTag'], { encoding: 'utf8' }).trim()
  : execFileSync('defaults', ['read', '-g', 'AppleLanguages'], { encoding: 'utf8' }).match(/\(\s*"?([^",\s]+)/)?.[1];
assert(osLocale, 'Could not read actual OS preferred language');
const expected = /^en(?:[-_]|$)/i.test(osLocale) ? 'en' : 'ar';
const other = expected === 'en' ? 'ar' : 'en';
const offline = process.argv.includes('--offline');
const expectedMotion = process.env.DUKKANA_E2E_EXPECT_REDUCED_MOTION;
assert(expectedMotion === undefined || ['true', 'false'].includes(expectedMotion));
function assertDisconnected() {
  // An operator must disconnect external interfaces; do not simulate webview network state.
  const external = Object.values(networkInterfaces()).flat().filter((address) =>
    !address.internal && !/^(169\.254\.|fe80:)/i.test(address.address));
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

async function withApp(check) {
  const port = await portForTest();
  const child = spawn(binary, [], { env: { ...process.env, TAURI_WEBDRIVER_PORT: String(port) }, stdio: 'inherit' });
  const stopped = new Promise((done) => child.once('close', done));
  child.once('error', (error) => console.error(error));
  let browser;
  try {
    const deadline = Date.now() + 30_000;
    while (!(await fetch(`http://127.0.0.1:${port}/status`, { signal: AbortSignal.timeout(1000) }).then((r) => r.ok).catch(() => false))) {
      assert(child.exitCode === null && Date.now() < deadline, 'Embedded WebDriver did not start');
      await delay(200);
    }
    browser = await remote({ hostname: '127.0.0.1', port, path: '/', capabilities: { browserName: 'tauri' }, logLevel: 'warn', connectionRetryCount: 0 });
    await browser.$('#app-shell').waitForDisplayed({ timeout: 30_000 });
    await check(browser);
  } finally {
    try { await browser?.deleteSession(); } finally {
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

try {
  await withApp(async (browser) => {
    await localeIs(browser, expected);
    await browser.$(`#lang-${other}`).click();
    await localeIs(browser, other);
    await browser.waitUntil(async () => (await readFile(store, 'utf8').then(JSON.parse).catch(() => ({}))).locale === other);
    await browser.$('#lang-ar').click();
    await localeIs(browser, 'ar');
    await browser.$('#nav-status').click();
    const sample = await browser.$('[data-testid="shell-number-sample"]');
    await sample.waitForDisplayed();
    assert.equal((await sample.getText()).replace(/[^0-9]/g, ''), '1234567890');
    assert(!/[\u0660-\u0669\u06f0-\u06f9]/u.test(await sample.getText()));
    const nativeReducedMotion = await browser.execute(() => matchMedia('(prefers-reduced-motion: reduce)').matches);
    if (expectedMotion !== undefined) assert.equal(String(nativeReducedMotion), expectedMotion, 'Native motion preference did not reach the webview');
    assert.equal(await browser.$('#app-shell').getAttribute('data-reduced-motion'), String(nativeReducedMotion));
    assert.equal(await browser.$('[data-testid="shell-transition"]').getAttribute('data-motion-reduced'), String(nativeReducedMotion));
    console.log(`Native webview reduced motion: ${nativeReducedMotion}`);
    await browser.$(`#lang-${other}`).click();
    await browser.waitUntil(async () => (await readFile(store, 'utf8').then(JSON.parse).catch(() => ({}))).locale === other);
  });
  await withApp((browser) => localeIs(browser, other));
  await writeFile(store, '{malformed');
  await withApp((browser) => localeIs(browser, expected));
  if (offline) assertDisconnected();
  console.log('Native locale, mirroring, persistence, corrupt store, digits and native motion preference checks passed');
  if (offline) console.log('Offline startup checks passed with external interfaces disconnected');
} finally {
  await unlink(store).catch((error) => { if (error.code !== 'ENOENT') throw error; });
  await rmdir(directory);
}
