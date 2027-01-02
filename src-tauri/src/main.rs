#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod measure;
mod server;

use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager};

type LocalDatabase = Mutex<Option<database::Database>>;

struct MaintenanceBusy(Arc<AtomicBool>);

struct BusyGuard(Arc<AtomicBool>);

impl Drop for BusyGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn try_acquire_busy(busy: &Arc<AtomicBool>) -> Result<BusyGuard, database::Failure> {
    busy.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .map(|_| BusyGuard(Arc::clone(busy)))
        .map_err(|_| database::Failure::BackupInProgress)
}

struct SchedulerStop(Arc<AtomicBool>);

const AUTOMATIC_CHECK_INTERVAL: Duration = Duration::from_secs(15 * 60);

async fn database_operation<T: Send + 'static>(
    app: tauri::AppHandle,
    operation: impl FnOnce(&mut database::Database) -> Result<T, database::Failure> + Send + 'static,
) -> Result<T, database::Failure> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<LocalDatabase>();
        let mut database = state
            .lock()
            .map_err(|_| database::Failure::OperationFailed)?;
        if database.is_none() {
            let directory = app
                .path()
                .app_data_dir()
                .map_err(|_| database::Failure::StorageUnavailable)?
                .join("database");
            *database = Some(database::Database::acquire(&directory)?);
        }
        operation(
            database
                .as_mut()
                .ok_or(database::Failure::OperationFailed)?,
        )
    })
    .await
    .map_err(|_| database::Failure::OperationFailed)?
}

#[tauri::command]
async fn database_status(app: tauri::AppHandle) -> database::Status {
    database_operation(app, |db| Ok(db.status()))
        .await
        .unwrap_or_else(|reason| database::Status::RecoveryRequired { reason })
}

#[tauri::command]
async fn database_initialize(app: tauri::AppHandle) -> database::Status {
    database_operation(app, |db| {
        db.initialize()?;
        Ok(db.status())
    })
    .await
    .unwrap_or_else(|reason| database::Status::RecoveryRequired { reason })
}

struct SetupRecoveryKey(zeroize::Zeroizing<String>);

impl serde::Serialize for SetupRecoveryKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0.as_str())
    }
}

#[tauri::command]
async fn database_recovery_key(
    app: tauri::AppHandle,
) -> Result<SetupRecoveryKey, database::Failure> {
    database_operation(app, |db| db.recovery_key().map(SetupRecoveryKey)).await
}

#[tauri::command]
async fn database_recovery_key_redisplay(
    app: tauri::AppHandle,
) -> Result<database::RecoveryKeyRedisplay, database::Failure> {
    database_operation(app, |db| db.request_recovery_key_redisplay()).await
}

#[tauri::command]
async fn database_confirm(app: tauri::AppHandle, saved: bool) -> database::Status {
    database_operation(app, move |db| {
        db.confirm(saved)?;
        Ok(db.status())
    })
    .await
    .unwrap_or_else(|reason| database::Status::RecoveryRequired { reason })
}

#[tauri::command]
async fn restore_backup(
    app: tauri::AppHandle,
    archive_path: String,
    recovery_key: String,
    confirmed: bool,
    safety_target: Option<String>,
) -> Result<database::Status, database::Failure> {
    let recovery_key = zeroize::Zeroizing::new(recovery_key);
    let busy = Arc::clone(&app.state::<MaintenanceBusy>().0);
    let _guard = try_acquire_busy(&busy)?;
    database_operation(app, move |db| {
        let target = safety_target
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        db.restore_backup(
            &PathBuf::from(archive_path),
            recovery_key,
            confirmed,
            target.as_deref(),
        )
    })
    .await
}

#[derive(Clone, serde::Serialize)]
struct BackupProgressEvent {
    stage: database::backup::BackupStage,
    kind: database::backup::BackupKind,
}

#[tauri::command]
async fn backup_status(
    app: tauri::AppHandle,
) -> Result<database::backup::BackupStatus, database::Failure> {
    database_operation(app, |db| {
        let default_target = db.default_backup_directory();
        db.backup_status(&default_target)
    })
    .await
}

#[tauri::command]
async fn backup_inspect_target(
    app: tauri::AppHandle,
    target_path: Option<String>,
) -> Result<database::backup::BackupTargetInfo, database::Failure> {
    database_operation(app, move |db| {
        let default_target = db.default_backup_directory();
        let override_path = target_path
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        match override_path {
            Some(path) => database::backup::inspect_target(db.directory(), &path),
            None => {
                let target =
                    database::backup::resolve_target(db.directory(), &default_target, None)?;
                database::backup::inspect_target(db.directory(), &target)
            }
        }
    })
    .await
}

#[tauri::command]
async fn backup_set_automatic_target(
    app: tauri::AppHandle,
    target_path: Option<String>,
) -> Result<database::backup::BackupTargetInfo, database::Failure> {
    let busy = Arc::clone(&app.state::<MaintenanceBusy>().0);
    let guard = try_acquire_busy(&busy)?;
    let result = database_operation(app, move |db| {
        let override_path = target_path
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        db.set_automatic_backup_target(override_path.as_deref())
    })
    .await;
    drop(guard);
    result
}

#[tauri::command]
async fn backup_create_manual(
    app: tauri::AppHandle,
    target_path: Option<String>,
) -> Result<database::backup::BackupRecord, database::Failure> {
    let busy = Arc::clone(&app.state::<MaintenanceBusy>().0);
    let guard = try_acquire_busy(&busy)?;
    let emitter = app.clone();
    let result = database_operation(app, move |db| {
        let override_path = target_path
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        db.create_manual_backup(override_path.as_deref(), |stage| {
            let _ = emitter.emit(
                "backup-progress",
                BackupProgressEvent {
                    stage,
                    kind: database::backup::BackupKind::Manual,
                },
            );
        })
    })
    .await;
    drop(guard);
    result
}

async fn run_automatic_backup_task(
    app: tauri::AppHandle,
) -> Result<Option<database::backup::BackupRecord>, database::Failure> {
    let busy = Arc::clone(&app.state::<MaintenanceBusy>().0);
    let guard = try_acquire_busy(&busy)?;
    let emitter = app.clone();
    let result = database_operation(app, move |db| {
        db.run_automatic_backup_if_due(|stage| {
            let _ = emitter.emit(
                "backup-progress",
                BackupProgressEvent {
                    stage,
                    kind: database::backup::BackupKind::Automatic,
                },
            );
        })
    })
    .await;
    drop(guard);
    result
}

#[tauri::command]
async fn backup_run_automatic_if_due(
    app: tauri::AppHandle,
) -> Result<Option<database::backup::BackupRecord>, database::Failure> {
    run_automatic_backup_task(app).await
}

fn spawn_automatic_backup_scheduler(app: tauri::AppHandle, stop: Arc<AtomicBool>) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(AUTOMATIC_CHECK_INTERVAL);
        // First tick fires immediately on launch for catch-up; subsequent ticks run while open.
        loop {
            interval.tick().await;
            if stop.load(Ordering::Acquire) {
                break;
            }
            let db_exists = app
                .path()
                .app_data_dir()
                .map(|dir| dir.join("database").join("protected.db").exists())
                .unwrap_or(false);
            if !db_exists {
                continue;
            }
            let _ = run_automatic_backup_task(app.clone()).await;
        }
    });
}

type EmbeddedServer = Mutex<Option<server::Server>>;

#[tauri::command]
fn server_status(server: tauri::State<EmbeddedServer>) -> server::ServerStatus {
    server
        .lock()
        .expect("server state poisoned")
        .as_ref()
        .map_or(server::ServerStatus::Unavailable, server::Server::status)
}

#[tauri::command]
fn shell_ready(app: tauri::AppHandle) {
    if std::env::args().any(|arg| arg == "--smoke-test") {
        // Distinguish a ready shell from an unrelated clean process exit.
        app.exit(42);
    }
}

#[cfg(feature = "desktop-e2e")]
#[tauri::command]
fn e2e_minimize(app: tauri::AppHandle) -> Result<(), String> {
    app.get_webview_window("main")
        .ok_or_else(|| "window unavailable".to_owned())?
        .minimize()
        .map_err(|_| "minimize failed".to_owned())
}

#[cfg(feature = "desktop-e2e")]
#[tauri::command]
fn e2e_window_state(app: tauri::AppHandle) -> Result<(bool, bool), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "window unavailable".to_owned())?;
    Ok((
        window
            .is_minimized()
            .map_err(|_| "window unavailable".to_owned())?,
        window
            .is_focused()
            .map_err(|_| "window unavailable".to_owned())?,
    ))
}

fn main() {
    let started = Instant::now();
    let options = measure::Options::from_args(std::env::args_os()).unwrap_or_else(|reason| {
        eprintln!("{reason}");
        std::process::exit(2);
    });

    let builder =
        tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }));
    #[cfg(feature = "desktop-e2e")]
    let builder = {
        let mut builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
        if let Ok(value) = std::env::var("DUKKANA_E2E_SIMULATE_MOTION") {
            let reduced = value
                .parse::<bool>()
                .expect("invalid simulated motion preference");
            let script = format!(
                r#"
                (() => {{
                    const nativeMatchMedia = window.matchMedia.bind(window);
                    window.matchMedia = (query) => {{
                        const result = nativeMatchMedia(query);
                        const media = query.replace(/\s+/g, '');
                        if (media === '(prefers-reduced-motion)' || media === '(prefers-reduced-motion:reduce)') {{
                            Object.defineProperty(result, 'matches', {{ value: {reduced} }});
                        }} else if (media === '(prefers-reduced-motion:no-preference)') {{
                            Object.defineProperty(result, 'matches', {{ value: !{reduced} }});
                        }}
                        return result;
                    }};
                }})();
            "#
            );
            builder = builder.plugin(
                tauri::plugin::Builder::<_, ()>::new("e2e-motion")
                    .js_init_script(script)
                    .build(),
            );
        }
        builder
    };
    let context = tauri::generate_context!();
    #[cfg(feature = "desktop-e2e")]
    let context = {
        let mut context = context;
        if let Ok(value) = std::env::var("DUKKANA_E2E_OFFLINE_PROXY_PORT") {
            let port = value
                .parse::<std::num::NonZeroU16>()
                .expect("invalid offline proxy port");
            let proxy = tauri::Url::parse(&format!("http://127.0.0.1:{port}")).unwrap();
            for window in &mut context.config_mut().app.windows {
                window.proxy_url = Some(proxy.clone());
            }
        }
        context
    };
    builder
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .manage(measure::Measurement::new(started, options))
        .manage(EmbeddedServer::new(None))
        .manage(LocalDatabase::new(None))
        .manage(MaintenanceBusy(Arc::new(AtomicBool::new(false))))
        .manage(SchedulerStop(Arc::new(AtomicBool::new(false))))
        .invoke_handler(tauri::generate_handler![
            shell_ready,
            server_status,
            database_status,
            restore_backup,
            database_initialize,
            database_recovery_key,
            database_recovery_key_redisplay,
            database_confirm,
            backup_status,
            backup_inspect_target,
            backup_set_automatic_target,
            backup_create_manual,
            backup_run_automatic_if_due,
            #[cfg(feature = "desktop-e2e")]
            e2e_minimize,
            #[cfg(feature = "desktop-e2e")]
            e2e_window_state,
            measure::measure_requested,
            measure::measure_ready,
            measure::measure_idle_memory,
            measure::measure_finish,
            measure::measure_failed
        ])
        .setup(|app| {
            if let Ok(directory) = app.path().resource_dir() {
                database::set_resource_directory(directory);
            }
            let server = match tauri::async_runtime::block_on(server::Server::start()) {
                Ok(server) => Some(server),
                Err(error) => {
                    eprintln!(
                        "embedded loopback server failed to start (kind={:?})",
                        error.kind()
                    );
                    None
                }
            };
            *app.state::<EmbeddedServer>()
                .lock()
                .expect("server state poisoned") = server;
            measure::start_watchdog(app.handle());
            let stop = Arc::clone(&app.state::<SchedulerStop>().0);
            spawn_automatic_backup_scheduler(app.handle().clone(), stop);
            Ok(())
        })
        .build(context)
        .expect("failed to build Dukkana")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(stop) = app.try_state::<SchedulerStop>() {
                    stop.0.store(true, Ordering::Release);
                }
                let server = app
                    .try_state::<EmbeddedServer>()
                    .and_then(|state| state.lock().expect("server state poisoned").take());
                if let Some(server) = server {
                    tauri::async_runtime::block_on(server.stop());
                }
            }
        });
}
