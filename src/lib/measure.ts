import { invoke, isTauri } from '@tauri-apps/api/core';
import { getDirection, parseStoredLocale } from './locale';
import { summarizeCallbackIntervals } from './motion-statistics';

const TOGGLE_COUNT = 20;
const TOGGLE_INTERVAL_MS = 300;
const STALL_TIMEOUT_MS = 1_000;

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function nextFrame(): Promise<void> {
  return new Promise((resolve) => requestAnimationFrame(() => resolve()));
}

function shellElement(id: string): HTMLElement {
  const element = document.getElementById(id);
  if (!element) throw new Error(`#${id} is not in the shell`);
  return element;
}

export async function waitForShellFonts(): Promise<void> {
  // Layout is what requests the fonts, so force it before reading `ready`.
  document.getElementById('shell-sidebar')?.getBoundingClientRect();
  await document.fonts.ready;
}

function assertShellRendered(): void {
  const { width, height } = shellElement('shell-sidebar').getBoundingClientRect();
  if (width === 0 || height === 0) throw new Error('the sidebar has no size');

  const cairo = [...document.fonts].filter((face) => face.family.replace(/["']/g, '') === 'Cairo');
  if (!cairo.some((face) => face.status === 'loaded')) throw new Error('Cairo did not load');
  if (cairo.some((face) => face.status === 'loading' || face.status === 'error')) {
    throw new Error('a Cairo font file is still loading or failed');
  }

  const { lang, dir } = document.documentElement;
  const locale = parseStoredLocale(lang);
  if (!locale || dir !== getDirection(locale)) {
    throw new Error(`language "${lang}" and direction "${dir}" are not applied`);
  }
}

/** Sends a click through the same handler a user's click reaches, and waits for the new view. */
async function waitForFirstInput(): Promise<void> {
  const target = shellElement('nav-status');
  target.click();
  while (target.getAttribute('aria-current') !== 'page') await delay(1);
}

async function waitForReadiness(): Promise<void> {
  await waitForShellFonts();
  await nextFrame();
  assertShellRendered();
  await waitForFirstInput();
}

async function measureShellMotion() {
  const intervals: number[] = [];
  let previous: number | undefined;
  let recording = true;
  let visibleThroughout = document.visibilityState === 'visible';

  const onVisibilityChange = () => {
    visibleThroughout = false;
  };
  const onFrame = () => {
    if (!recording) return;
    const now = performance.now();
    if (previous !== undefined) intervals.push(now - previous);
    previous = now;
    requestAnimationFrame(onFrame);
  };

  document.addEventListener('visibilitychange', onVisibilityChange);
  requestAnimationFrame(onFrame);

  // Readiness left the status view open, so every click changes the view.
  for (let toggle = 0; toggle < TOGGLE_COUNT; toggle += 1) {
    shellElement(toggle % 2 === 0 ? 'nav-home' : 'nav-status').click();
    await delay(TOGGLE_INTERVAL_MS);
  }

  // A stall at the end has no closing callback, so count the time it has lasted.
  const stalled = await Promise.race([
    nextFrame().then(() => false),
    delay(STALL_TIMEOUT_MS).then(() => true),
  ]);
  recording = false;
  if (stalled && previous !== undefined) intervals.push(performance.now() - previous);
  document.removeEventListener('visibilitychange', onVisibilityChange);

  return {
    scenario: 'shell-view-toggle-v1',
    valueKind: 'requestAnimationFrame callback intervals',
    isDisplayedFrameTime: false,
    note: 'Callback intervals approximate smoothness. They are not displayed-frame times.',
    ...summarizeCallbackIntervals(intervals),
    reduceMotion: window.matchMedia('(prefers-reduced-motion: reduce)').matches,
    visibleThroughout,
  };
}

/** Does nothing unless the app was started with `--measure`. */
export async function runMeasurementIfRequested(): Promise<void> {
  if (!isTauri() || !(await invoke<boolean>('measure_requested'))) return;

  try {
    await waitForReadiness();
    await invoke('measure_ready');
    await invoke('measure_idle_memory');
    const motion = await measureShellMotion();
    await invoke('measure_finish', { timestamp: new Date().toISOString(), motion });
  } catch (error) {
    await invoke('measure_failed', { reason: String(error) });
  }
}
