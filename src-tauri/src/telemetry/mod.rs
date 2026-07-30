//! GPU telemetry worker. OPEN CORE.
//! TODO(antigravity): PROMPT #6 — background loop that polls the remote host
//! and emits `telemetry://sample` events; feeds the xid parser and emits
//! `alert://xid`. Prefer DCGM (`dcgmi`) when present, else nvidia-smi.

pub mod nvidia_smi;
pub mod xid;

use serde::Serialize;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GpuProcess { pub pid: u32, pub name: String, pub used_mem_mb: u64 }

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GpuSample {
    pub index: u32,
    pub name: String,
    pub util_pct: u32,
    pub mem_used_mb: u64,
    pub mem_total_mb: u64,
    pub temp_c: i32,
    pub power_w: u32,
    pub processes: Vec<GpuProcess>,
}
