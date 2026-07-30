//! TAEKKANG Terminal — Rust core (OPEN SOURCE).
//! Everything in this crate runs fully offline. No Pro backend dependency.

mod commands;
mod ssh;
mod telemetry;
mod keystore;

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::host_list,
            commands::host_upsert,
            commands::host_remove,
            commands::session_open,
            commands::session_close,
            commands::pty_write,
            commands::pty_resize,
            commands::sftp_list,
            commands::telemetry_start,
            commands::telemetry_stop,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TAEKKANG Terminal");
}
