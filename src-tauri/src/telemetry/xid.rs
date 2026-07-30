//! Xid / NVRM error mapping. OPEN CORE.
//! TODO(antigravity): PROMPT #6b — scan the log/telemetry stream for Xid codes
//! and NVRM errors; map codes to plain-language causes; emit XidAlert.
//! The XidAlert shape is REUSED by the Pro push relay later — don't reshape it.

/// Map a known Xid code to a human-readable cause.
pub fn xid_meaning(code: u32) -> &'static str {
    match code {
        13 => "Graphics engine exception",
        31 => "GPU memory page fault",
        43 => "GPU stopped processing (channel error)",
        48 => "Double-bit ECC error (DBE)",
        63 | 64 => "ECC page retirement / row remap event",
        79 => "GPU has fallen off the bus",
        _  => "Unrecognized Xid — check NVIDIA Xid reference",
    }
}
