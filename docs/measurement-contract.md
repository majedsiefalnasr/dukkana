# Measurement contract

The release app measures itself with `--measure` and writes one JSON report. The decisions behind it are in [ADR 0004](adr/0004-desktop-ci-and-measurement.md). No value here is a CI gate.

## Run it

```sh
# One launch, report written by the app
dukkana --measure --measure-out report.json

# From process start: one launch, or the ten-launch average
node scripts/run-measure.mjs <app executable> --out measure-run.json
node scripts/run-measure.mjs <app executable> --launches 10 --out measure-run.json

# After an interruption, continue from measure-run.json.partial
node scripts/run-measure.mjs <app executable> --launches 10 --out measure-run.json --resume
```

On macOS, pass the binary inside the bundle: `Dukkana.app/Contents/MacOS/dukkana`.

| App flag               | Meaning                                                                                                                                                                                                                |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--measure`            | Run the scenario, write the report, exit                                                                                                                                                                               |
| `--measure-out <path>` | Report path. Default: `measure-report.json` in the app's local data folder (`~/Library/Application Support/io.github.majedsiefalnasr.dukkana` on macOS, `%LOCALAPPDATA%\io.github.majedsiefalnasr.dukkana` on Windows) |
| `--idle-ms <n>`        | Idle time before the memory sample. Default 30000. Shorter values are only for quick checks                                                                                                                            |

Exit codes: `0` report written, `1` measurement failed (reason on stderr), `2` invalid flags.

Keep the screen unlocked and the window visible. A webview that is not drawn may stop delivering frames. A missing frame times out after one second, and the native watchdog also bounds readiness and the scenario. Incomplete runs exit with `1`.

You can work alongside Dukkana if it stays visible and receives no input, including pointer movement over the window. Leave space for each new window. Each launch can change focus. A hidden or fully covered webview may stop drawing even on an unlocked Mac. Other work can affect the timings. The runner starts the executable directly to time process creation and does not force activation.

### Interrupted batches

The runner records each attempt and saves each validated report and startup time in `<out>.partial` before printing `Ready`. It stops at a failed launch. Once the runner has exited, use the same command with `--resume` on the same machine and boot. The runner checks the executable path, size and modification time, options and saved samples, but cannot verify the machine or boot; same-machine/same-boot continuity is an operator attestation. A failed first launch after boot cannot be repeated. For a fresh batch use a different `--out`.

The final JSON replaces `<out>` only when all requested samples are saved. The runner then removes the checkpoint. Normal-launch samples from different runner invocations do not count as one ten-launch average; all such timings and reports are preserved, and the average remains `not_measured`. A separate first-launch-after-boot report is not part of that average, so ten new consecutive normal launches after resuming can still produce one.

## What one run does

1. Wait for readiness: the sidebar has a size, the Cairo files in use are loaded, a frame has been requested and delivered, the document has a supported language with its matching direction, and a first click on a navigation button has changed the view.
2. Print `DUKKANA_MEASURE_READY` to stdout.
3. Wait for the entrance transition to settle, then start a separate idle period and sample memory. Real interaction or visibility changes during the measurement invalidate the run.
4. Run the motion scenario, write the report, exit.

The first click is dispatched by the page after verifying that the status button is inactive and its center is hit-testable. Readiness requires it to become active and the home button to become inactive. This proves the interface responds to synthetic input; the operating system input path is not exercised.

## Report, schema version 1

| Field                  | Value                                                                                                            |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `schemaVersion`        | `1`                                                                                                              |
| `appVersion`           | Version from `tauri.conf.json`                                                                                   |
| `platform`             | `windows` or `macos`                                                                                             |
| `architecture`         | `x86_64` or `aarch64`: the running binary, so an Intel build under Rosetta says `x86_64`                         |
| `osVersion`            | Operating system version                                                                                         |
| `timestamp`            | UTC, ISO 8601, when the scenario ended                                                                           |
| `buildProfile`         | `release` or `debug`                                                                                             |
| `startup.readinessMs`  | Time from the start of the app's `main` to readiness                                                             |
| `startup.measuredFrom` | `app_main`. It misses the time the system takes to load the process; use the runner's figure for startup targets |

### `memory`

| Field                      | Value                                                                                                          |
| -------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `metric`                   | `private_working_set` on Windows, `physical_footprint` on macOS                                                |
| `status`                   | `measured`, `unavailable`, or `manual` (reserved for a figure added by hand)                                   |
| `bytes`                    | Number when measured, otherwise `null`                                                                         |
| `reason`                   | `null` when measured, otherwise why there is no number                                                         |
| `processCount`             | Required for measured Windows samples: how many processes were summed (at least the app, browser and renderer) |
| `idleMs`, `requiredIdleMs` | Actual idle time, and the required 30000                                                                       |
| `idleRequirementMet`       | `false` means the sample is not a 30-second baseline                                                           |

The two metrics are different quantities. Do not compare them with each other.

**Windows** sums `PrivateWorkingSetSize` ([`PROCESS_MEMORY_COUNTERS_EX2`](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2)) for the app and every process WebView2 lists for its environment, which excludes its crash handler. `PrivateUsage` is not used: it is committed memory, not the working set. The field needs Windows 10 22H2 or Windows 11 22H2 with the September 2023 update. If the process list is empty, lacks a browser or renderer, includes invalid IDs, or any process cannot be read, the status is `unavailable` instead of a partial sum. Close other Dukkana windows first, because they share the same WebView2 processes.

**macOS** always reports `unavailable`. Checked on macOS 27.3 (arm64) on 2026-12-29:

- The app's three WebKit processes (GPU, WebContent, Networking) have parent PID 1.
- `footprint --targetChildren <app pid>` reported only the app and missed all three.
- The interfaces that expose the link are private, so the app does not use them.
- Comparing WebKit PIDs before and after launch did find three new processes, but any other app that opens a web view at that moment would be counted too.

For a manual figure, repeat that PID comparison on a quiet Mac, then run `footprint <app pid> <new pids>`. Record it as manual, not as a measured result.

### `motion`

The scenario `shell-view-toggle-v1` changes the shell view 20 times, 300 ms apart.

| Field                                                              | Value                                                                                        |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- |
| `scenario`                                                         | `shell-view-toggle-v1`                                                                       |
| `valueKind`                                                        | `requestAnimationFrame callback intervals`                                                   |
| `isDisplayedFrameTime`                                             | Always `false`                                                                               |
| `note`                                                             | The same warning in words                                                                    |
| `count`                                                            | Valid intervals                                                                              |
| `discardedCount`                                                   | Negative or non-finite intervals left out                                                    |
| `shareAtOrBelow20Ms`                                               | 0 to 1, or `null` without intervals                                                          |
| `maxIntervalMs`, `p50IntervalMs`, `p95IntervalMs`, `p99IntervalMs` | Milliseconds (nearest rank), or `null` without intervals                                     |
| `targetMet`                                                        | At least 95% of intervals at or below 20 ms, and none above 50 ms. `false` without intervals |
| `reduceMotion`                                                     | Whether the system asked for reduced motion                                                  |
| `visibleThroughout`                                                | `false` means the page was hidden at some point, so the values are not usable                |

Recording starts in a delivered animation callback before the first toggle. An interval is the time between two callbacks being run, read from `performance.now()`. If the closing callback does not arrive within one second, the measurement fails without inventing an interval. It includes scheduling delay, so it can exceed 20 ms without a dropped frame. In headless Chromium on the development Mac, about 85% of intervals were at or below 20 ms while the browser's own frame timestamps showed 100%. Read a missed target as a reason to look closer, not as proof of visible jank. The target also assumes a display of at least 60 Hz.

## Runner result

`scripts/run-measure.mjs` times each launch from just before the process is created until it reads the readiness signal. It fails on missing, mislabelled or internally inconsistent fields, and rejects a timed-out launch while closing its own pipe and terminating only its child process. Slow but consistent reports remain valid.

| Field                           | Value                                                                                                                     |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `schemaVersion`                 | `1`                                                                                                                       |
| `startup.measuredFrom`          | `process_spawn`                                                                                                           |
| `attempts`                      | All launch attempts, including failed or interrupted attempts and any separate first launch                               |
| `startup.completedLaunchesMs`   | One time per entry in `reports`, in completion order                                                                      |
| `startup.averageOfTenLaunches`  | `measured` only for ten consecutive completed launches within one invocation, otherwise `not_measured`                    |
| `startup.firstLaunchAfterBoot`  | `measured` only with `--first-after-boot`, otherwise `not_measured`. Never part of the average                            |
| `startup.consecutiveLaunchesMs` | Times from the last uninterrupted sequence, excluding the first launch after boot                                         |
| `systemUptimeSeconds`           | Uptime when the run began. The runner cannot tell whether the app already ran since boot, so check this against the claim |
| `firstLaunchReport`, `reports`  | The app reports described above                                                                                           |

Ten launches with the full idle time take about seven minutes. Add `--idle-ms 0` when only startup matters; the reports then show `idleRequirementMet: false`.
