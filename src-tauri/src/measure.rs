//! `--measure` mode. The report contract is documented in `docs/measurement-contract.md`.

use std::{
    ffi::OsString,
    fs,
    io::Write,
    path::PathBuf,
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use serde_json::{json, Value};
use tauri::{AppHandle, Manager, State, WebviewWindow};

/// Printed to stdout at readiness so an external runner can time process start to usable shell.
const READY_SIGNAL: &str = "DUKKANA_MEASURE_READY";
const REQUIRED_IDLE: Duration = Duration::from_secs(30);
const READINESS_LIMIT: Duration = Duration::from_secs(60);
const SCENARIO_LIMIT: Duration = Duration::from_secs(60);

pub struct Options {
    output: Option<PathBuf>,
    idle: Duration,
}

impl Options {
    /// `Ok(None)` means `--measure` was not requested.
    pub fn from_args(args: impl Iterator<Item = OsString>) -> Result<Option<Self>, String> {
        let mut requested = false;
        let mut options = Self {
            output: None,
            idle: REQUIRED_IDLE,
        };
        let mut args = args.skip(1);
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--measure") => requested = true,
                Some("--measure-out") => {
                    let path = args.next().ok_or("--measure-out needs a file path")?;
                    options.output = Some(path.into());
                }
                Some("--idle-ms") => {
                    let millis = args
                        .next()
                        .and_then(|value| value.to_str()?.parse().ok())
                        .ok_or("--idle-ms needs a whole number of milliseconds")?;
                    options.idle = Duration::from_millis(millis);
                }
                _ => {}
            }
        }
        Ok(requested.then_some(options))
    }
}

#[derive(Default)]
struct Progress {
    ready_at: Option<Instant>,
    memory: Option<Value>,
}

pub struct Measurement {
    started: Instant,
    options: Option<Options>,
    progress: Mutex<Progress>,
}

impl Measurement {
    pub fn new(started: Instant, options: Option<Options>) -> Self {
        Self {
            started,
            options,
            progress: Mutex::default(),
        }
    }
}

/// The page cannot time itself out: a webview that is not being drawn (locked screen, covered
/// window) gets no frames and its timers stall.
pub fn start_watchdog(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let measurement = app.state::<Measurement>();
        let Some(options) = &measurement.options else {
            return;
        };
        thread::sleep(READINESS_LIMIT);
        let ready_at = measurement.progress.lock().unwrap().ready_at;
        let Some(ready_at) = ready_at else {
            return fail(
                &app,
                "the shell was not ready within 60 seconds; \
                 the screen must be unlocked and the window visible",
            );
        };
        thread::sleep((options.idle + SCENARIO_LIMIT).saturating_sub(ready_at.elapsed()));
        fail(
            &app,
            "the motion scenario did not finish within 60 seconds after the idle period; \
             the screen must stay unlocked and the window visible",
        );
    });
}

#[tauri::command]
pub fn measure_requested(measurement: State<Measurement>) -> bool {
    measurement.options.is_some()
}

#[tauri::command]
pub fn measure_ready(measurement: State<Measurement>) {
    if measurement.options.is_none() {
        return;
    }
    measurement.progress.lock().unwrap().ready_at = Some(Instant::now());
    // Launching without a runner may leave stdout closed; the report does not depend on it.
    let mut stdout = std::io::stdout();
    let _ = writeln!(stdout, "{READY_SIGNAL}").and_then(|()| stdout.flush());
}

/// Waits here rather than in the page so no page timer runs during the idle period.
#[tauri::command(async)]
pub fn measure_idle_memory(
    window: WebviewWindow,
    measurement: State<Measurement>,
) -> Result<(), String> {
    let options = measurement.options.as_ref().ok_or("not measuring")?;
    let ready_at = measurement.progress.lock().unwrap().ready_at;
    ready_at.ok_or("the shell has not reported readiness")?;

    let idle_started_at = Instant::now();
    thread::sleep(options.idle);
    let idle = idle_started_at.elapsed();
    let mut memory = sample_memory(&window);
    memory["idleMs"] = json!(idle.as_millis() as u64);
    memory["requiredIdleMs"] = json!(REQUIRED_IDLE.as_millis() as u64);
    memory["idleRequirementMet"] = json!(idle >= REQUIRED_IDLE);
    measurement.progress.lock().unwrap().memory = Some(memory);
    Ok(())
}

#[tauri::command]
pub fn measure_finish(
    app: AppHandle,
    measurement: State<Measurement>,
    timestamp: String,
    motion: Value,
) {
    let Some(options) = &measurement.options else {
        return;
    };
    match write_report(&app, &measurement, options, timestamp, motion) {
        Ok(path) => {
            let _ = writeln!(std::io::stdout(), "Measurement report: {}", path.display());
            app.exit(0);
        }
        Err(reason) => fail(&app, &reason),
    }
}

#[tauri::command]
pub fn measure_failed(app: AppHandle, measurement: State<Measurement>, reason: String) {
    if measurement.options.is_some() {
        fail(&app, &reason);
    }
}

fn fail(app: &AppHandle, reason: &str) {
    let _ = writeln!(std::io::stderr(), "Measurement failed: {reason}");
    app.exit(1);
}

fn write_report(
    app: &AppHandle,
    measurement: &Measurement,
    options: &Options,
    timestamp: String,
    motion: Value,
) -> Result<PathBuf, String> {
    let progress = measurement.progress.lock().unwrap();
    let ready_at = progress.ready_at.ok_or("no readiness was recorded")?;
    let memory = progress.memory.as_ref().ok_or("no memory was recorded")?;
    let readiness = ready_at.duration_since(measurement.started);

    let report = json!({
        "schemaVersion": 1,
        "appVersion": app.package_info().version.to_string(),
        "platform": std::env::consts::OS,
        "architecture": std::env::consts::ARCH,
        "osVersion": tauri_plugin_os::version().to_string(),
        "timestamp": timestamp,
        "buildProfile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "startup": {
            "readinessMs": readiness.as_secs_f64() * 1000.0,
            "measuredFrom": "app_main",
        },
        "memory": memory,
        "motion": motion,
    });

    let path = match &options.output {
        Some(path) => path.clone(),
        None => app
            .path()
            .app_local_data_dir()
            .map_err(|error| error.to_string())?
            .join("measure-report.json"),
    };
    let write = || {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, format!("{report:#}\n"))
    };
    write().map_err(|error| format!("could not write {}: {error}", path.display()))?;
    Ok(path)
}

#[cfg(not(target_os = "windows"))]
fn sample_memory(_window: &WebviewWindow) -> Value {
    json!({
        "metric": "physical_footprint",
        "status": "unavailable",
        "bytes": null,
        "reason": "No public macOS API links the WebKit helper processes to this app, \
                   so an app-only figure would leave them out. \
                   See docs/measurement-contract.md for the manual check.",
    })
}

#[cfg(target_os = "windows")]
fn sample_memory(window: &WebviewWindow) -> Value {
    match windows_memory::private_working_set(window) {
        Ok((bytes, process_count)) => json!({
            "metric": "private_working_set",
            "status": "measured",
            "bytes": bytes,
            "processCount": process_count,
            "reason": null,
        }),
        Err(reason) => json!({
            "metric": "private_working_set",
            "status": "unavailable",
            "bytes": null,
            "reason": reason,
        }),
    }
}

#[cfg(target_os = "windows")]
mod windows_memory {
    use std::{collections::BTreeSet, mem::size_of, sync::mpsc};

    use tauri::WebviewWindow;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Environment, ICoreWebView2Environment8, COREWEBVIEW2_PROCESS_KIND_BROWSER,
        COREWEBVIEW2_PROCESS_KIND_RENDERER,
    };
    use windows::{
        core::{Interface, Owned},
        Win32::System::{
            ProcessStatus::{
                GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX2,
            },
            Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION},
        },
    };

    /// Sums this process and its WebView2 processes. One unreadable process fails the whole
    /// sample: a partial sum would look like a real, lower figure.
    pub fn private_working_set(window: &WebviewWindow) -> Result<(u64, usize), String> {
        let (sender, receiver) = mpsc::channel();
        window
            .with_webview(move |webview| {
                let _ = sender.send(webview_process_ids(&webview.environment()));
            })
            .map_err(|error| format!("could not reach the webview: {error}"))?;
        let mut process_ids = receiver
            .recv()
            .map_err(|error| format!("could not reach the webview: {error}"))?
            .map_err(|error| format!("could not list the WebView2 processes: {error}"))?;
        if process_ids.is_empty()
            || process_ids.contains(&0)
            || process_ids.contains(&std::process::id())
        {
            return Err("WebView2 did not provide a complete helper process list".into());
        }
        process_ids.insert(std::process::id());

        let mut bytes = 0;
        for &process_id in &process_ids {
            bytes += process_private_working_set(process_id)?;
        }
        Ok((bytes, process_ids.len()))
    }

    fn webview_process_ids(
        environment: &ICoreWebView2Environment,
    ) -> windows::core::Result<BTreeSet<u32>> {
        let environment: ICoreWebView2Environment8 = environment.cast()?;
        let mut process_ids = BTreeSet::new();
        let mut has_browser = false;
        let mut has_renderer = false;
        // SAFETY: `with_webview` runs this on the thread that owns the COM objects, and every
        // out pointer refers to a live local.
        unsafe {
            let processes = environment.GetProcessInfos()?;
            let mut count = 0;
            processes.Count(&mut count)?;
            for index in 0..count {
                let mut process_id = 0;
                let info = processes.GetValueAtIndex(index)?;
                info.ProcessId(&mut process_id)?;
                let mut kind = Default::default();
                info.Kind(&mut kind)?;
                has_browser |= kind == COREWEBVIEW2_PROCESS_KIND_BROWSER;
                has_renderer |= kind == COREWEBVIEW2_PROCESS_KIND_RENDERER;
                if process_id <= 0 || !process_ids.insert(process_id as u32) {
                    return Ok(BTreeSet::new());
                }
            }
        }
        if !has_browser || !has_renderer {
            // The environment must contain the browser and a renderer for this visible view.
            process_ids.clear();
        }
        Ok(process_ids)
    }

    fn process_private_working_set(process_id: u32) -> Result<u64, String> {
        let mut counters = PROCESS_MEMORY_COUNTERS_EX2 {
            cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
            ..Default::default()
        };
        // SAFETY: `Owned` closes the handle, and `cb` states the size of the EX2 structure that
        // the pointer refers to.
        unsafe {
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id)
                .map(|handle| Owned::new(handle))
                .and_then(|process| {
                    GetProcessMemoryInfo(
                        *process,
                        (&raw mut counters).cast::<PROCESS_MEMORY_COUNTERS>(),
                        counters.cb,
                    )
                })
        }
        .map_err(|error| format!("could not read memory of process {process_id}: {error}"))?;

        // Windows without the September 2023 update does not fill this field.
        if counters.PrivateWorkingSetSize == 0 {
            return Err("this Windows version does not report PrivateWorkingSetSize".into());
        }
        Ok(counters.PrivateWorkingSetSize as u64)
    }
}
