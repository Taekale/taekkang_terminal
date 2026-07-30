//! Tauri command surface — the IPC contract (docs/OSS_CORE_SPEC.md).
//! Signatures are FIXED; the TS side (src/lib/ipc.ts) mirrors them.
//! Fallible commands return `AppResult<T>` (= Result<T, Diag>), so every
//! failure reaches the frontend as the SAME structured diagnostic block.
//!
//! Bodies are stubs — implementation is split to Antigravity. Each stub already
//! returns a proper Diag so the error path is testable before the happy path.

use serde::{Deserialize, Serialize};
use crate::error::{AppResult, Diag};
use crate::logging::log_diag;

#[derive(Serialize, Deserialize, Clone)]
pub struct Host {
    pub id: String,
    pub label: String,
    pub address: String,
    pub port: u16,
    pub user: String,
    pub auth_kind: String, // "password" | "key"
    pub key_ref: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: i64,
}

/// Log a diag and return it as Err in one step. Use inside commands:
/// `return fail(diag!("ssh","session_open","...").with("host", addr));`
fn fail<T>(d: Diag) -> AppResult<T> {
    log_diag(&d);
    Err(d)
}

// ---- host management (TODO(antigravity): PROMPT #5 — persist via keystore) ----
#[tauri::command]
pub fn host_list() -> Vec<Host> {
    tracing::debug!(op = "host_list", "listing hosts");
    vec![]
}

#[tauri::command]
pub fn host_upsert(host: Host) -> Host {
    tracing::debug!(op = "host_upsert", id = %host.id, "upsert host");
    host
}

#[tauri::command]
pub fn host_remove(id: String) {
    tracing::debug!(op = "host_remove", %id, "remove host");
}

// ---- session / PTY (TODO(antigravity): PROMPT #1 — russh session + PTY) ----
#[tauri::command]
pub async fn session_open(host_id: String) -> AppResult<String> {
    tracing::info!(op = "session_open", %host_id, "opening session");
    fail(diag!("ssh", "session_open", "not implemented (PROMPT #1)")
        .with("host_id", host_id)
        .hint("implement russh session in src-tauri/src/ssh/mod.rs; this stub proves the error path works"))
}

#[tauri::command]
pub async fn session_close(session_id: String) {
    tracing::info!(op = "session_close", %session_id, "closing session");
}

#[tauri::command]
pub async fn pty_write(session_id: String, _data: String) -> AppResult<()> {
    fail(diag!("ssh", "pty_write", "not implemented (PROMPT #1)").with("session", session_id))
}

#[tauri::command]
pub async fn pty_resize(session_id: String, cols: u16, rows: u16) -> AppResult<()> {
    fail(diag!("ssh", "pty_resize", "not implemented (PROMPT #1)")
        .with("session", session_id)
        .with("size", format!("{cols}x{rows}")))
}

// ---- SFTP (TODO(antigravity): PROMPT #1 — sftp subsystem) ----
#[tauri::command]
pub async fn sftp_list(session_id: String, path: String) -> AppResult<Vec<FileEntry>> {
    fail(diag!("sftp", "sftp_list", "not implemented (PROMPT #1)")
        .with("session", session_id)
        .with("path", path))
}

// ---- telemetry (TODO(antigravity): PROMPT #6 — spawn worker, emit events) ----
#[tauri::command]
pub async fn telemetry_start(session_id: String, interval_ms: u64) -> AppResult<()> {
    tracing::info!(op = "telemetry_start", %session_id, interval_ms, "starting telemetry");
    fail(diag!("telemetry", "telemetry_start", "not implemented (PROMPT #6)")
        .with("session", session_id)
        .with("interval_ms", interval_ms.to_string()))
}

#[tauri::command]
pub async fn telemetry_stop(session_id: String) {
    tracing::info!(op = "telemetry_stop", %session_id, "stopping telemetry");
}
