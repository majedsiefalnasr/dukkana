import { invoke, isTauri } from '@tauri-apps/api/core';
import { getDirection, parseStoredLocale } from './locale';
import { summarizeCallbackIntervals } from './motion-statistics';

const TOGGLE_COUNT = 20;
const TOGGLE_INTERVAL_MS = 300;
const STALL_TIMEOUT_MS = 1_000;

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function nextFrame(stage: string, onFrame?: () => void): Promise<void> {
  return new Promise((resolve, reject) => {
    const frame = requestAnimationFrame(() => {
      clearTimeout(timeout);
      onFrame?.();
      resolve();
    });
    const timeout = setTimeout(() => {
      cancelAnimationFrame(frame);
      reject(new Error(`No animation frame arrived within one second (${stage}; visibility=${document.visibilityState}; focus=${document.hasFocus()})`));
    }, STALL_TIMEOUT_MS);
  });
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
  if (document.visibilityState !== 'visible') throw new Error('The shell is not visible');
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
  const home = shellElement('nav-home');
  if (target.getAttribute('aria-current') === 'page' || home.getAttribute('aria-current') !== 'page') {
    throw new Error('The shell is not in its initial view');
  }
  const { x, y, width, height } = target.getBoundingClientRect();
  if (!target.contains(document.elementFromPoint(x + width / 2, y + height / 2))) {
    throw new Error('The status navigation button cannot be hit');
  }
  target.click();
  while (target.getAttribute('aria-current') !== 'page') await nextFrame('first input');
  if (home.getAttribute('aria-current') === 'page') throw new Error('The home view is still active');
}

async function waitForReadiness(): Promise<void> {
  await waitForShellFonts();
  await nextFrame('readiness');
  assertShellRendered();
  await waitForFirstInput();
}

async function measureShellMotion() {
  const intervals: number[] = [];
  let previous: number | undefined;
  let frame = 0;
  let visibleThroughout = document.visibilityState === 'visible';

  const onVisibilityChange = () => {
    visibleThroughout = false;
  };
  const onFrame = () => {
    const now = performance.now();
    if (previous !== undefined) intervals.push(now - previous);
    previous = now;
    frame = requestAnimationFrame(onFrame);
  };

  document.addEventListener('visibilitychange', onVisibilityChange);
  try {
    // Establish a callback before the first click so its scheduling delay is counted.
    await nextFrame('motion opening frame', onFrame);
    for (let toggle = 0; toggle < TOGGLE_COUNT; toggle += 1) {
      shellElement(toggle % 2 === 0 ? 'nav-home' : 'nav-status').click();
      await delay(TOGGLE_INTERVAL_MS);
    }
    // A timeout is not a callback interval; fail if the closing frame never arrives.
    await nextFrame('motion closing frame');
  } finally {
    cancelAnimationFrame(frame);
    document.removeEventListener('visibilitychange', onVisibilityChange);
  }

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

  let interrupted = false;
  const onInteraction = (event: Event) => {
    if (event.isTrusted) interrupted = true;
  };
  const events = ['pointerdown', 'pointermove', 'keydown', 'wheel', 'touchstart', 'visibilitychange'];
  for (const event of events) document.addEventListener(event, onInteraction, true);
  try {
    await waitForReadiness();
    await invoke('measure_ready');
    // Readiness is input acceptance. The view's entrance must finish before idle starts.
    const transition = document.querySelector('[data-testid="shell-transition"]');
    if (!transition) throw new Error('The shell transition is missing');
    while (getComputedStyle(transition).opacity !== '1') await nextFrame('entrance settling');
    if (interrupted) throw new Error('The measurement was interrupted by user input or visibility change');
    await invoke('measure_idle_memory');
    if (interrupted) throw new Error('The idle period was interrupted by user input or visibility change');
    const motion = await measureShellMotion();
    if (interrupted) throw new Error('The measurement was interrupted by user input or visibility change');
    await invoke('measure_finish', { timestamp: new Date().toISOString(), motion });
  } catch (error) {
    await invoke('measure_failed', { reason: String(error) });
  } finally {
    for (const event of events) document.removeEventListener(event, onInteraction, true);
  }
}
