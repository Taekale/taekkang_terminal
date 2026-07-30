# Debugging & logs

Errors here are designed to be **understood by Claude at a glance**. Backend (Rust) and frontend (TypeScript) both emit the *same* diagnostic block, so whatever you paste — from a terminal, a log file, or the browser console — reads identically.

## The diagnostic block

Every failure renders like this:

```text
┌─ [TAEKKANG error] ssh · session_open
│ host_id  h_9f2
│ error    authentication failed
│ cause    ← russh: key rejected by server
│ hint     auth failed — the key in the keystore may not match the host's authorized_keys, or the password is wrong
│ time     2026-07-30T09:32:11.482Z
└─
```

Field meanings: `module · op` = where it happened; `ctx` rows (host, session, path, gpu…) = the specifics; `error` = the top-level message; `cause ←` = the source chain, outermost first; `hint` = a plain-language likely cause when we recognize the error; `time` = RFC3339.

The block is greppable: search `[TAEKKANG error]` (or `[TAEKKANG warn]`), or the log target `taekkang::diag`.

## Where logs go

- **Dev (`pnpm tauri dev`):** the Rust block prints to the terminal (colored, stderr); frontend blocks print to the app's devtools console.
- **Log file (both sinks share the format, no color):**
  - macOS: `~/Library/Application Support/taekkang/logs/taekkang.log`
  - Windows: `%APPDATA%\taekkang\logs\taekkang.log`
  - Linux: `~/.local/share/taekkang/logs/taekkang.log`
- **In-app:** the "Copy diagnostics" button (error boundary, and later a menu item) copies the recent frontend blocks + the log-file path as one pasteable blob.

## Turn up verbosity

Set `TAEKKANG_LOG` before launching. Examples:

```bash
TAEKKANG_LOG=debug pnpm tauri dev          # everything
TAEKKANG_LOG=taekkang_lib=trace pnpm tauri dev   # just our crate, max detail
```

Default is `info` globally + `debug` for our crate.

## Getting help fast (the paste-to-Claude workflow)

1. Reproduce the error.
2. Grab the diagnostic block(s) — from the terminal, the console, or `taekkang.log` (or click **Copy diagnostics**).
3. Paste to Claude with one line of what you were doing ("clicked connect on host X"). That's it — the block already carries module, op, context, cause chain, and hint.

The blocks are self-contained, so you rarely need to explain more. If Claude needs deeper detail, re-run with `TAEKKANG_LOG=debug` and paste the surrounding lines too.

## Note on the stubs

The v0.1 command stubs already return **real diagnostic blocks** (e.g. `not implemented (PROMPT #1)`). That's intentional: the *error path* works before the happy path does, so you can launch the app, click Connect, and confirm errors surface and log correctly on day one. As Antigravity implements each `TODO`, it replaces the stub's `Err(...)` with the real logic while keeping the same `Diag` on failure — add `.with(...)` context and `.chain(err)` for the source chain (see `src-tauri/src/error.rs`).
