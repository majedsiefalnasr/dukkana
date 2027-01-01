#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod measure;
mod server;

use std::{sync::Mutex, time::Instant};
use tauri::Manager;

type LocalDatabase = Mutex<Option<database::Database>>;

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
        .invoke_handler(tauri::generate_handler![
            shell_ready,
            server_status,
            database_status,
            database_initialize,
            database_recovery_key,
            database_recovery_key_redisplay,
            database_confirm,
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
            Ok(())
        })
        .build(context)
        .expect("failed to build Dukkana")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                let server = app
                    .try_state::<EmbeddedServer>()
                    .and_then(|state| state.lock().expect("server state poisoned").take());
                if let Some(server) = server {
                    tauri::async_runtime::block_on(server.stop());
                }
            }
        });
}
