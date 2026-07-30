//! Tauri command surface — the IPC contract (docs/OSS_CORE_SPEC.md).
//! Signatures are FIXED; the TS side (src/lib/ipc.ts) mirrors them.
//! Fallible commands return `AppResult<T>` (= Result<T, Diag>).
//!
//! Host commands are backed by an IN-MEMORY store for now so the Sidebar works
//! end-to-end. TODO(antigravity): PROMPT #5 — swap HostStore's backing for the
//! encrypted keystore (persist across restarts; secrets to keystore).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;
use crate::error::{AppResult, Diag};
use crate::logging::log_diag;
use crate::ssh;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: i64,
}

/// Returned by `session_open`. The frontend destructures `{ sessionId }`.
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OpenedSession {
    pub session_id: String,
}

/// In-memory host registry. Registered via `.manage()` in lib.rs.
#[derive(Default)]
pub struct HostStore(pub Mutex<HashMap<String, Host>>);

fn fail<T>(d: Diag) -> AppResult<T> {
    log_diag(&d);
    Err(d)
}

// ---- host management (in-memory; PROMPT #5 swaps in encrypted persistence) ----
#[tauri::command]
pub fn host_list(store: State<'_, HostStore>) -> Vec<Host> {
    let map = store.0.lock().unwrap();
    let mut v: Vec<Host> = map.values().cloned().collect();
    v.sort_by(|a, b| a.label.cmp(&b.label));
    tracing::debug!(op = "host_list", count = v.len(), "listing hosts");
    v
}

#[tauri::command]
pub fn host_upsert(mut host: Host, store: State<'_, HostStore>) -> Host {
    if host.id.is_empty() {
        host.id = format!("h_{}", &uuidish());
    }
    tracing::info!(op = "host_upsert", id = %host.id, label = %host.label, "upsert host");
    store.0.lock().unwrap().insert(host.id.clone(), host.clone());
    host
}

#[tauri::command]
pub fn host_remove(id: String, store: State<'_, HostStore>) {
    tracing::info!(op = "host_remove", %id, "remove host");
    store.0.lock().unwrap().remove(&id);
}

// ---- session / PTY ----

#[tauri::command]
pub async fn session_open(
    host_id: String,
    store: State<'_, HostStore>,
    registry: State<'_, ssh::SessionRegistry>,
    app: tauri::AppHandle,
) -> AppResult<OpenedSession> {
    tracing::info!(op = "session_open", %host_id, "opening session");

    // Look up the host to get connection details.
    let host = {
        let map = store.0.lock().unwrap();
        map.get(&host_id).cloned().ok_or_else(|| {
            Diag::error("ssh", "session_open", "host not found")
                .with("host_id", &host_id)
                .hint("the host may have been removed — refresh the host list")
        })?
    };

    let session_id = format!("sess_{}", uuidish());
    let addr = format!("{}:{}", host.address, host.port);

    ssh::connect(
        session_id.clone(),
        &addr,
        &host.user,
        app.clone(),
        registry.0.clone(),
    )
    .await
    .map_err(|mut d| {
        d.ctx.insert("session".into(), session_id.clone());
        log_diag(&d);
        d
    })?;

    Ok(OpenedSession { session_id })
}

#[tauri::command]
pub async fn session_close(
    session_id: String,
    registry: State<'_, ssh::SessionRegistry>,
) -> AppResult<()> {
    tracing::info!(op = "session_close", %session_id, "closing session");
    ssh::disconnect(&registry.0, &session_id).await;
    Ok(())
}

#[tauri::command]
pub async fn pty_write(
    session_id: String,
    data: String,
    registry: State<'_, ssh::SessionRegistry>,
) -> AppResult<()> {
    ssh::write(&registry.0, &session_id, data.into_bytes())
        .await
        .map_err(|d| {
            log_diag(&d);
            d
        })
}

#[tauri::command]
pub async fn pty_resize(
    session_id: String,
    cols: u16,
    rows: u16,
    registry: State<'_, ssh::SessionRegistry>,
) -> AppResult<()> {
    ssh::resize(&registry.0, &session_id, cols as u32, rows as u32)
        .await
        .map_err(|d| {
            log_diag(&d);
            d
        })
}

// ---- SFTP (decoupled: stub until russh-sftp works with 0.45) ----
#[tauri::command]
pub async fn sftp_list(session_id: String, path: String) -> AppResult<Vec<FileEntry>> {
    fail(diag!("sftp", "sftp_list", "SFTP not yet implemented")
        .with("session", session_id)
        .with("path", path)
        .hint("SFTP depends on russh-sftp compatibility with russh 0.45 — coming soon"))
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

/// Tiny non-crypto unique-ish id (good enough for local host ids).
/// PROMPT #5 can replace with a real uuid crate if desired.
fn uuidish() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    format!("{:x}", n)
}
