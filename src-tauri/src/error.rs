//! Unified error + the shared **diagnostic block** format.
//!
//! One rule: every failure — whether logged to file, printed to stderr, or
//! returned to the frontend — renders as the SAME block. That block is
//! designed to be copy-pasted to Claude and understood instantly: module,
//! operation, context, the full cause chain, and a hint when we know one.
//!
//! Example rendered block:
//! ```text
//! ┌─ [TAEKKANG error] ssh · session_open
//! │ session  sess_ab12
//! │ host     10.0.0.5:22
//! │ error    authentication failed
//! │ cause    ← russh: key rejected by server
//! │ hint     the key in the keystore doesn't match the host's authorized_keys
//! │ time     2026-07-30T09:32:11.482Z
//! └─
//! ```

use serde::Serialize;
use std::collections::BTreeMap;

/// A structured, copy-pasteable diagnostic. Serializes to JSON for the
/// frontend and renders to the block above for logs. Keep this shape stable —
/// the TS side (`src/lib/logger.ts`) mirrors it, and the Pro push relay will
/// reuse it later.
#[derive(Debug, Clone, Serialize)]
pub struct Diag {
    pub tag: &'static str, // always "TAEKKANG"
    pub level: &'static str, // "error" | "warn"
    pub module: String,    // "ssh" | "sftp" | "telemetry" | "keystore" | ...
    pub op: String,        // the operation, e.g. "session_open"
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub ctx: BTreeMap<String, String>, // session, host, path, gpu, pid...
    pub error: String,     // the top-level message
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub caused_by: Vec<String>, // source chain, outermost first
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>, // known-cause suggestion
    pub time: String,      // RFC3339
}

impl Diag {
    pub fn error(module: &str, op: &str, error: impl Into<String>) -> Self {
        let error = error.into();
        let hint = known_hint(module, &error.to_lowercase());
        Diag {
            tag: "TAEKKANG",
            level: "error",
            module: module.into(),
            op: op.into(),
            ctx: BTreeMap::new(),
            error,
            caused_by: Vec::new(),
            hint,
            time: now_rfc3339(),
        }
    }

    /// Add a context field. Chainable: `.with("host", addr).with("session", id)`.
    pub fn with(mut self, key: &str, val: impl Into<String>) -> Self {
        self.ctx.insert(key.into(), val.into());
        self
    }

    /// Attach a cause. Call once per layer, outermost first.
    pub fn cause(mut self, c: impl Into<String>) -> Self {
        self.caused_by.push(c.into());
        // re-evaluate hint now that we know more
        if self.hint.is_none() {
            let joined = format!("{} {}", self.error, self.caused_by.join(" "));
            self.hint = known_hint(&self.module, &joined.to_lowercase());
        }
        self
    }

    /// Attach the whole `std::error::Error` source chain at once.
    pub fn chain(mut self, err: &(dyn std::error::Error)) -> Self {
        let mut src = err.source();
        while let Some(e) = src {
            self.caused_by.push(e.to_string());
            src = e.source();
        }
        self
    }

    pub fn hint(mut self, h: impl Into<String>) -> Self {
        self.hint = Some(h.into());
        self
    }

    /// Render the human block used in logs. Same content as the JSON.
    pub fn render_block(&self) -> String {
        let mut s = format!(
            "┌─ [{} {}] {} · {}\n",
            self.tag, self.level, self.module, self.op
        );
        for (k, v) in &self.ctx {
            s.push_str(&format!("│ {:<8} {}\n", k, v));
        }
        s.push_str(&format!("│ {:<8} {}\n", "error", self.error));
        for c in &self.caused_by {
            s.push_str(&format!("│ {:<8} ← {}\n", "cause", c));
        }
        if let Some(h) = &self.hint {
            s.push_str(&format!("│ {:<8} {}\n", "hint", h));
        }
        s.push_str(&format!("│ {:<8} {}\n└─", "time", self.time));
        s
    }
}

impl std::fmt::Display for Diag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.render_block())
    }
}

/// A best-effort table of known causes → plain-language hints. Grow this as
/// real errors show up; a good hint turns a paste-to-Claude round trip into a
/// self-serve fix.
fn known_hint(module: &str, lower: &str) -> Option<String> {
    let h = |s: &str| Some(s.to_string());
    match module {
        "ssh" | "sftp" => {
            if lower.contains("auth") || lower.contains("rejected") || lower.contains("denied") {
                return h("auth failed — the key in the keystore may not match the host's authorized_keys, or the password is wrong");
            }
            if lower.contains("connection refused") {
                return h("nothing is listening on that host/port — check the port and that sshd is running / firewall allows it");
            }
            if lower.contains("timed out") || lower.contains("timeout") {
                return h("host unreachable — check the address, VPN, and that the box is powered on");
            }
            if lower.contains("host key") || lower.contains("known_hosts") {
                return h("host key changed or unknown — verify the fingerprint before trusting it");
            }
            if lower.contains("channel") && (lower.contains("eof") || lower.contains("closed")) {
                return h("the remote shell closed unexpectedly — the server may have terminated the session or the process exited");
            }
            if lower.contains("subsystem") {
                return h("the SFTP subsystem is not available — check that the server's sshd_config has 'Subsystem sftp' configured");
            }
            if lower.contains("disconnect") {
                return h("the server forcibly disconnected — check server logs, session limits, or idle timeout settings");
            }
            if lower.contains("passphrase") || (lower.contains("key") && lower.contains("encrypt")) {
                return h("the SSH key is encrypted with a passphrase — supply the passphrase or use an unencrypted key for now");
            }
            if lower.contains("no route") || lower.contains("network unreachable") {
                return h("no network route to the host — check your network connection, VPN, and that the address is correct");
            }
            if lower.contains("resolve") || lower.contains("dns") || lower.contains("no such host") {
                return h("hostname could not be resolved — check the address for typos or DNS configuration");
            }
        }
        "telemetry" => {
            if lower.contains("not found") || lower.contains("no such file") {
                return h("nvidia-smi isn't on the remote PATH — the host may have no NVIDIA driver, or try the DCGM path");
            }
            if lower.contains("permission") {
                return h("the SSH user can't run nvidia-smi/dcgmi — check group membership or sudo policy");
            }
        }
        "keystore" => {
            if lower.contains("keychain") || lower.contains("no backend") {
                return h("OS keychain unavailable — fall back to the encrypted-file store with a passphrase");
            }
        }
        _ => {}
    }
    None
}

fn now_rfc3339() -> String {
    use time::OffsetDateTime;
    OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "unknown-time".into())
}

/// Convenience alias for command signatures: `-> AppResult<T>`.
pub type AppResult<T> = Result<T, Diag>;

/// Build + log + return an error in one step from inside a command.
/// Usage: `return Err(diag!("ssh", "session_open", "authentication failed").with("host", addr));`
#[macro_export]
macro_rules! diag {
    ($module:expr, $op:expr, $err:expr) => {
        $crate::error::Diag::error($module, $op, $err)
    };
}
