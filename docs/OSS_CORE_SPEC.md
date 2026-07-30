# OSS Core Spec — v0.1 (Month 1–2)

The goal of v0.1 is a **complete, standalone open-source app** with zero Pro dependencies: you can connect to a GPU box, move files, and watch the GPUs live — and it feels clean enough that people star it. No account, no backend, no monetization yet. Monetization hooks come in v0.2+ (see [ROADMAP.md](ROADMAP.md)).

**Definition of done for v0.1:** a new user clones, runs `pnpm tauri dev`, adds a host, connects, opens a shell, drags a file over SFTP, and sees live GPU util/VRAM/temp update in the right-hand panel — with an Xid error surfaced if one occurs.

---

## Feature list

### F1 — Connection & host management
- Add / edit / remove a host (address, port, user, auth method).
- Auth via password **or** SSH key (key loaded from the local keystore).
- Sidebar list of saved hosts; one click connects.
- Connection status states: disconnected / connecting / connected / error, each with a distinct visual (mint = connected, red = error).

### F2 — Interactive terminal
- xterm.js view bound to a live SSH shell channel (PTY).
- Correct resize handling (SIGWINCH → remote PTY).
- Log highlighting: detect and color `Xid`, `NVRM`, and generic `ERROR`/`WARN` lines. Xid/NVRM get mint/purple emphasis + an interactive popup (F5).

### F3 — SFTP file transfer
- Dual-pane or drawer file browser (local ↔ remote).
- Upload, download, delete, mkdir, rename.
- Transfer progress; graceful handling of large files and permission errors (error copy per [frontend-design](../README.md#design-system): say what failed and how to fix it).

### F4 — Live GPU telemetry
- Rust worker polls the remote host on an interval (default 2s) and streams samples to the frontend via Tauri events.
- Primary source: `nvidia-smi --query-gpu=... --format=csv,noheader,nounits`. Optional richer source: DCGM (`dcgmi`) if present on the host.
- Metrics per GPU: index, name, utilization %, VRAM used/total, temperature, power draw, and running process list.
- Right-hand dashboard renders one card per GPU; values update live; sparklines from the in-memory ring buffer.

### F5 — Xid / NVRM detection
- Parse telemetry + log stream for Xid codes and NVRM errors.
- Map common Xid codes → human-readable cause (e.g. Xid 79 → "GPU fell off the bus"; Xid 63/64 → ECC/page retirement).
- Surface an in-app popup with the code, plain-language meaning, and the affected GPU/PID. (In v0.2 this same event also feeds the Pro push relay — design the event shape now so it's reusable.)

### F6 — Local keystore
- Encrypt credentials & SSH keys at rest on-device (OS keychain where available; otherwise an encrypted file with a key derived from a user passphrase).
- Plaintext never written to disk; never leaves the device in v0.1.

### F7 — On-device history
- Store recent telemetry samples locally (SQLite or an embedded KV) with a bounded retention window.
- A simple history view: pick a GPU + time range, see a line chart. Local only — no server.

### F8 — Shell & theme
- Borderless minimalist window, sidebar, dark theme engine driven by [`theme.css`](../src/styles/theme.css) tokens.
- Keyboard-first: quick host switch, command palette stub. Visible focus states; respect reduced-motion.

---

## IPC command surface

The contract between the React frontend and the Rust core. Keep names stable; mirror payload types in [`src/types/`](../src/types) and the Rust structs in `src-tauri/src/commands.rs`.

| Command | Direction | Payload → Result |
|---|---|---|
| `host_list` | FE→core | `()` → `Host[]` |
| `host_upsert` | FE→core | `Host` → `Host` |
| `host_remove` | FE→core | `{ id }` → `()` |
| `session_open` | FE→core | `{ hostId }` → `{ sessionId }` |
| `session_close` | FE→core | `{ sessionId }` → `()` |
| `pty_write` | FE→core | `{ sessionId, data }` → `()` |
| `pty_resize` | FE→core | `{ sessionId, cols, rows }` → `()` |
| `sftp_list` | FE→core | `{ sessionId, path }` → `FileEntry[]` |
| `sftp_transfer` | FE→core | `{ sessionId, src, dst, dir }` → progress events |
| `telemetry_start` | FE→core | `{ sessionId, intervalMs }` → `()` |
| `telemetry_stop` | FE→core | `{ sessionId }` → `()` |
| `keystore_put` / `keystore_get` | FE→core | credential ref → `()` / secret handle |

| Event (core→FE) | Payload |
|---|---|
| `pty://data` | `{ sessionId, data }` |
| `telemetry://sample` | `{ sessionId, gpus: GpuSample[] }` |
| `alert://xid` | `{ sessionId, gpuIndex, xid, meaning, pid? }` |
| `session://status` | `{ sessionId, status }` |

---

## Work split — Claude ↔ Antigravity

Divide by whether a task needs a **live local dev loop** (real Tauri build, real SSH target, real GPU, live UI preview) or is **specifiable up front**.

**Claude (this session) owns — done or scaffolded here:**
- Repo structure, configs, the three docs, the design-token theme.
- The IPC contract above (names + types), so both sides build against a fixed interface.
- Rust module stubs and TS type mirrors with `TODO(antigravity)` markers.

**Antigravity owns — needs the local toolchain + hardware:**
- Implementing russh session/PTY/SFTP against a real server and iterating on edge cases.
- The telemetry worker parsing real `nvidia-smi`/`dcgmi` output on an actual GPU host.
- Wiring xterm.js to live PTY streams and tuning resize/latency.
- UI polish with live preview (spacing, motion, focus states) against the design tokens.
- Cross-platform Tauri build/signing (macOS + Windows).

Hand-off prompts for each Antigravity task are in the chat message that accompanies this repo. Each `TODO(antigravity)` in the code maps to one of those prompts.

## Explicitly NOT in v0.1
Push alerts · sync · accounts · cost dashboard · referral integration · mobile. All v0.2+. Keeping them out is what lets v0.1 ship fast and stay a clean, forkable core.
