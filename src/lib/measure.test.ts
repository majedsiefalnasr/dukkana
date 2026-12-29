import { afterEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { runMeasurementIfRequested } from './measure';

vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => true, invoke: vi.fn() }));

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  vi.clearAllMocks();
});

function mockShell({ stallAtEnd = false, initiallyActive = false } = {}) {
  vi.useFakeTimers();
  let active = initiallyActive ? 'status' : 'home';
  let clicks = 0;
  let callbackTime = 0;
  const bounds = { x: 0, y: 0, width: 100, height: 50 };
  const button = (view: string) => ({
    getBoundingClientRect: () => bounds,
    contains: (target: unknown) => target === status,
    getAttribute: () => active === view ? 'page' : null,
    click: () => {
      active = view;
      clicks += 1;
      if (clicks === 2) callbackTime += 120;
    },
  });
  const home = button('home');
  const status = button('status');
  const elements = { 'shell-sidebar': home, 'nav-home': home, 'nav-status': status };
  vi.stubGlobal('document', {
    getElementById: (id: keyof typeof elements) => elements[id],
    fonts: Object.assign([{ family: 'Cairo', status: 'loaded' }], { ready: Promise.resolve() }),
    documentElement: { lang: 'en', dir: 'ltr' },
    visibilityState: 'visible',
    hasFocus: () => false,
    elementFromPoint: () => status,
    querySelector: () => ({}),
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
  });
  vi.stubGlobal('getComputedStyle', () => ({ opacity: '1' }));
  vi.stubGlobal('window', { matchMedia: () => ({ matches: false }) });
  vi.spyOn(performance, 'now').mockImplementation(() => callbackTime);
  vi.stubGlobal('requestAnimationFrame', (callback: FrameRequestCallback) => setTimeout(() => {
    if (stallAtEnd && clicks === 21) return;
    callbackTime += 16;
    callback(callbackTime);
  }, 16));
  vi.stubGlobal('cancelAnimationFrame', clearTimeout);
  vi.mocked(invoke).mockImplementation(async (command) => command === 'measure_requested' ? true : undefined);
}

describe('measurement mode', () => {
  it('includes the first measured click stall in callback intervals', async () => {
    mockShell();
    const run = runMeasurementIfRequested();
    await vi.runAllTimersAsync();
    await run;
    expect(invoke).toHaveBeenCalledWith('measure_finish', expect.objectContaining({
      motion: expect.objectContaining({ maxIntervalMs: 136, targetMet: false }),
    }));
  });

  it('fails instead of inventing a callback interval when the final frame never arrives', async () => {
    mockShell({ stallAtEnd: true });
    const run = runMeasurementIfRequested();
    await vi.runAllTimersAsync();
    await run;
    expect(invoke).toHaveBeenCalledWith('measure_failed', expect.objectContaining({ reason: expect.stringContaining('No animation frame arrived within one second (motion closing frame; visibility=visible; focus=false)') }));
    expect(invoke).not.toHaveBeenCalledWith('measure_finish', expect.anything());
  });

  it('signals readiness before waiting for the entrance transition to settle', async () => {
    mockShell();
    let opacity = '0';
    vi.stubGlobal('getComputedStyle', () => ({ opacity }));
    const run = runMeasurementIfRequested();
    await vi.advanceTimersByTimeAsync(100);
    expect(invoke).toHaveBeenCalledWith('measure_ready');
    expect(invoke).not.toHaveBeenCalledWith('measure_idle_memory');
    opacity = '1';
    await vi.runAllTimersAsync();
    await run;
    expect(invoke).toHaveBeenCalledWith('measure_idle_memory');
  });

  it('invalidates a run when real input interrupts idle', async () => {
    mockShell();
    vi.mocked(invoke).mockImplementation(async (command) => {
      if (command === 'measure_requested') return true;
      if (command === 'measure_idle_memory') {
        const registration = vi.mocked(document.addEventListener).mock.calls.find(([event]) => event === 'keydown');
        const listener = registration?.[1] as EventListener;
        listener({ isTrusted: true } as Event);
      }
    });
    const run = runMeasurementIfRequested();
    await vi.runAllTimersAsync();
    await run;
    expect(invoke).toHaveBeenCalledWith('measure_failed', expect.objectContaining({ reason: expect.stringContaining('idle period was interrupted') }));
    expect(invoke).not.toHaveBeenCalledWith('measure_finish', expect.anything());
  });

  it('rejects readiness when the status button is covered', async () => {
    mockShell();
    document.elementFromPoint = () => null;
    const run = runMeasurementIfRequested();
    await vi.runAllTimersAsync();
    await run;
    expect(invoke).toHaveBeenCalledWith('measure_failed', expect.objectContaining({ reason: expect.stringContaining('cannot be hit') }));
    expect(invoke).not.toHaveBeenCalledWith('measure_ready');
  });

  it('does not signal readiness if the status view is already active', async () => {
    mockShell({ initiallyActive: true });
    const run = runMeasurementIfRequested();
    await vi.runAllTimersAsync();
    await run;
    expect(invoke).toHaveBeenCalledWith('measure_failed', expect.anything());
    expect(invoke).not.toHaveBeenCalledWith('measure_ready');
  });
});
