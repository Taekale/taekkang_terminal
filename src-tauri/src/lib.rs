//! TAEKKANG Terminal — Rust core (OPEN SOURCE).
//! Everything in this crate runs fully offline. No Pro backend dependency.

#[macro_use]
mod error;
mod logging;
mod commands;
mod ssh;
mod telemetry;
mod keystore;

pub fn run() {
    // Initialize logging FIRST so even early failures produce a diagnostic block.
    logging::init();

    let result = std::panic::catch_unwind(|| {
        tauri::Builder::default()
            .manage(commands::HostStore::default())
            .manage(ssh::SessionRegistry::default())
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
    });

    if let Err(_) = result {
        // panic hook already logged a block; make the exit obvious.
        tracing::error!("TAEKKANG exited due to a panic (see the block above)");
        std::process::exit(1);
    } else if let Ok(Err(e)) = result {
        let d = error::Diag::error("app", "run", e.to_string())
            .hint("Tauri failed to start — check tauri.conf.json and that the frontend dev server is on :1420");
        logging::log_diag(&d);
        std::process::exit(1);
    }
}
