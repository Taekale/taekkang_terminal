//! Parse `nvidia-smi` CSV output into GpuSample. OPEN CORE.
//! TODO(antigravity): PROMPT #6a — run over the SSH channel:
//!   nvidia-smi --query-gpu=index,name,utilization.gpu,memory.used,\
//!     memory.total,temperature.gpu,power.draw --format=csv,noheader,nounits
//! and parse per-GPU rows. Add a DCGM path (`dcgmi dmon`) as the richer source.

use super::GpuSample;

/// Parse one CSV line -> GpuSample. Returns None on malformed input.
pub fn parse_line(_line: &str) -> Option<GpuSample> {
    // TODO(antigravity): implement + unit test with real sample rows.
    None
}
