#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod measure;

use std::time::Instant;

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
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    builder
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .manage(measure::Measurement::new(started, options))
        .invoke_handler(tauri::generate_handler![
            shell_ready,
            measure::measure_requested,
            measure::measure_ready,
            measure::measure_idle_memory,
            measure::measure_finish,
            measure::measure_failed
        ])
        .setup(|app| {
            measure::start_watchdog(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run Dukkana");
}
