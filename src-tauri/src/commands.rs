//! Tauri command surface — the IPC contract (docs/OSS_CORE_SPEC.md).
//! These signatures are FIXED; the TS side (src/lib/ipc.ts) mirrors them.
//! Bodies are stubs — implementation is split to Antigravity (see prompts).

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Host {
    pub id: String,
    pub label: String,
    pub address: String,
    pub port: u16,
    pub user: String,
    // auth stored by reference; secret lives in the keystore
    pub auth_kind: String,      // "password" | "key"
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

// ---- host management (TODO(antigravity): PROMPT #5 — persist via keystore) ----
#[tauri::command] pub fn host_list() -> Vec<Host> { vec![] }
#[tauri::command] pub fn host_upsert(host: Host) -> Host { host }
#[tauri::command] pub fn host_remove(_id: String) {}

// ---- session / PTY (TODO(antigravity): PROMPT #1 — russh session + PTY) ----
#[tauri::command] pub async fn session_open(_host_id: String) -> Result<String, String> {
    Err("not implemented: PROMPT #1".into())
}
#[tauri::command] pub async fn session_close(_session_id: String) {}
#[tauri::command] pub async fn pty_write(_session_id: String, _data: String) {}
#[tauri::command] pub async fn pty_resize(_session_id: String, _cols: u16, _rows: u16) {}

// ---- SFTP (TODO(antigravity): PROMPT #1 — sftp subsystem) ----
#[tauri::command] pub async fn sftp_list(_session_id: String, _path: String) -> Result<Vec<FileEntry>, String> {
    Err("not implemented: PROMPT #1".into())
}

// ---- telemetry (TODO(antigravity): PROMPT #6 — spawn worker, emit events) ----
#[tauri::command] pub async fn telemetry_start(_session_id: String, _interval_ms: u64) {}
#[tauri::command] pub async fn telemetry_stop(_session_id: String) {}
