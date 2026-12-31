#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod measure;
mod server;

use std::{sync::Mutex, time::Instant};
use tauri::Manager;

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

fn main() {
    let started = Instant::now();
    let options = measure::Options::from_args(std::env::args_os()).unwrap_or_else(|reason| {
        eprintln!("{reason}");
        std::process::exit(2);
    });

    let builder = tauri::Builder::default();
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
        .invoke_handler(tauri::generate_handler![
            shell_ready,
            server_status,
            measure::measure_requested,
            measure::measure_ready,
            measure::measure_idle_memory,
            measure::measure_finish,
            measure::measure_failed
        ])
        .setup(|app| {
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
