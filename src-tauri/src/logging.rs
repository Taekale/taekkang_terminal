//! Logging setup. Two sinks, one format:
//!   - stderr (pretty, colored) for `pnpm tauri dev`
//!   - a rolling file so users can grab logs and paste them to Claude
//!
//! Every error goes through `log_diag`, which prints the shared diagnostic
//! block from `error.rs`. General progress uses normal `tracing` macros.
//!
//! Verbosity: set `TAEKKANG_LOG` (e.g. `TAEKKANG_LOG=debug`). Default:
//! `info` globally, `debug` for our crate.

use crate::error::Diag;
use std::path::PathBuf;
use std::sync::OnceLock;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

// The non-blocking file writer's guard must live for the whole program.
static GUARD: OnceLock<WorkerGuard> = OnceLock::new();

/// Where the log file lives. Tell users this path in the UI's "Copy diagnostics".
pub fn log_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("taekkang")
        .join("logs")
}

pub fn init() {
    let dir = log_dir();
    let _ = std::fs::create_dir_all(&dir);

    let file_appender = tracing_appender::rolling::daily(&dir, "taekkang.log");
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);
    let _ = GUARD.set(guard);

    let filter = EnvFilter::try_from_env("TAEKKANG_LOG")
        .unwrap_or_else(|_| EnvFilter::new("info,taekkang_lib=debug"));

    tracing_subscriber::registry()
        .with(filter)
        // stderr — colored, with target + timestamps, for dev
        .with(fmt::layer().with_target(true).with_ansi(true))
        // file — no color, so pasted logs stay clean
        .with(
            fmt::layer()
                .with_ansi(false)
                .with_target(true)
                .with_writer(file_writer),
        )
        .init();

    set_panic_hook();
    tracing::info!(dir = %dir.display(), "logging initialized");
}

/// Log a structured diagnostic. This is the ONLY way errors should be logged,
/// so every failure looks identical everywhere. Multi-line block is emitted at
/// error/warn level; the `target` makes it greppable as `taekkang::diag`.
pub fn log_diag(d: &Diag) {
    match d.level {
        "warn" => tracing::warn!(target: "taekkang::diag", "\n{}", d.render_block()),
        _ => tracing::error!(target: "taekkang::diag", "\n{}", d.render_block()),
    }
}

/// Turn panics into a diagnostic block instead of a raw backtrace dump, so an
/// unexpected crash is as readable as a handled error.
fn set_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".into());
        let loc = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unknown".into());
        let d = Diag::error("panic", "runtime", msg)
            .with("location", loc)
            .hint("this is an unexpected crash — copy this whole block to Claude with what you were doing");
        // panics may fire before/after the subscriber; print raw too
        eprintln!("{}", d.render_block());
        log_diag(&d);
    }));
}
