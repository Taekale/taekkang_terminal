//! SSH + SFTP over russh. OPEN CORE.
//! TODO(antigravity): PROMPT #1 — implement against a real server.
//!
//! Responsibilities:
//!   - open an authenticated russh session (password or key from keystore)
//!   - request a PTY channel; pipe bytes <-> Tauri events (pty://data / pty_write)
//!   - handle window resize (pty_resize -> SIGWINCH)
//!   - open the SFTP subsystem for sftp_list / transfers with progress events
//!
//! Keep a session registry (session_id -> handle) so commands can address sessions.

// placeholder to keep the module compiling
pub struct SshSession;
