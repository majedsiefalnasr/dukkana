#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tauri::command]
fn shell_ready(app: tauri::AppHandle) {
    if std::env::args().any(|arg| arg == "--smoke-test") {
        // Distinguish a ready shell from an unrelated clean process exit.
        app.exit(42);
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![shell_ready])
        .run(tauri::generate_context!())
        .expect("failed to run Dukkana");
}
