# DEV_SSH.md — SSH Implementation Notes

Developer notes for the SSH / PTY subsystem (PROMPT #1).

## Architecture

```
┌────────────────────────────────────┐
│         Frontend (TS/React)        │
│  ipc.ts:session.open(hostId)       │
│         .write(sid, data)          │
│         .resize(sid, cols, rows)   │
│  events.onPtyData(cb)              │
│  events.onStatus(cb)               │
└────────────────┬───────────────────┘
                 │  Tauri IPC
┌────────────────▼───────────────────┐
│         commands.rs                │
│  session_open → ssh::connect()     │
│  pty_write    → ssh::write()       │
│  pty_resize   → ssh::resize()      │
│  session_close→ ssh::disconnect()  │
└────────────────┬───────────────────┘
                 │
┌────────────────▼───────────────────┐
│         ssh/mod.rs                 │
│                                    │
│  SessionRegistry (Tauri state)     │
│    HashMap<session_id, Handle>     │
│      └─ cmd_tx: Sender<PtyCmd>     │
│      └─ ssh_handle (for new chs)  │
│                                    │
│  PTY Actor Task (tokio::spawn)     │
│    OWNS the russh Channel          │
│    tokio::select! {                │
│      channel.wait() → pty://data   │
│      cmd_rx.recv()  → write/resize │
│    }                               │
└────────────────────────────────────┘
```

### Actor pattern rationale

russh's `Channel` is `!Clone`.  It cannot be stored in the registry and simultaneously
read from in a background task.  The actor pattern solves this:

- **One task owns the channel** and runs a `tokio::select!` loop.
- The **registry stores an `mpsc::Sender<PtyCmd>`** to send Write / Resize / Close
  commands to the actor.
- **Events are emitted only from the actor task** — no `Handler::data` callback duplication.

### Session lifecycle

1. `session_open(host_id)` → look up host, generate `sess_<id>`, call `ssh::connect()`
2. `ssh::connect()` → TCP connect → key auth → open channel → PTY → shell → spawn actor
3. Actor emits `pty://data` for remote output, `session://status` on connect/disconnect
4. `pty_write` / `pty_resize` → send `PtyCmd` via `cmd_tx`
5. `session_close` → send `PtyCmd::Close` → actor closes channel, removes from registry

## russh 0.45 specifics

### authenticate_publickey takes `&mut self`
The `Handle::authenticate_publickey` method requires `&mut self`.  The ssh_handle must
be declared `mut` in `connect()` and passed as `&mut` to `try_key_auth()`.

### Channel type
Channels are `russh::Channel<russh::client::Msg>`.  The `wait()` method returns
`Option<ChannelMsg>` with variants: `Data`, `ExtendedData`, `Eof`, `ExitStatus`,
`ExitSignal`, `WindowAdjusted`, etc.

### CryptoVec
Data from `ChannelMsg::Data` is a `CryptoVec` which `Deref`s to `[u8]`.  We use
`String::from_utf8_lossy()` to convert — terminal output is almost always UTF-8 but
lossy conversion avoids panics on invalid sequences.

### Host key verification
`check_server_key` currently accepts all keys with a warning.  This is adequate for
dev/iteration but **must** be replaced with a known_hosts check before shipping.
TODO: PROMPT #5 should integrate this with the keystore.

## Auth

### Current: key auth from `~/.ssh/`
Tries `id_ed25519` → `id_rsa` → `id_ecdsa` in order.  Unencrypted keys only for now.
If the key has a passphrase, `load_secret_key` returns an error and the key is skipped.

### Not yet wired: password auth
The `Host` struct has `auth_kind: "password" | "key"` but no password field in the
frontend or the `session_open` IPC payload.  Password auth requires:
1. A password field in the connection dialog (frontend)
2. A password parameter in `session_open` (or a keystore lookup)
3. Calling `handle.authenticate_password(user, password)` in `connect()`

This is blocked on the keystore (PROMPT #5) — plaintext passwords must never be
stored unencrypted.

## SFTP

### Status: stubbed
`sftp_list` returns a `Diag` error ("SFTP not yet implemented").

### Path forward
The `russh-sftp` crate (v2.x) requires `russh ^0.61`.  Options:
1. **Upgrade russh** to 0.61+ and use `russh-sftp` 2.x — cleanest path
2. **Pin `russh-sftp`** to an older version compatible with 0.45 — may not exist
3. **Implement raw SFTP** over the subsystem channel — significant effort

The `ssh_handle` is stored in the registry specifically so a second channel can be
opened for SFTP without a new connection.

## Build findings

### Windows build
- `cargo build` succeeds (library compiles, 8 warnings from unrelated stubs).
- The binary link step may fail if a previous `.exe` is still running (OS error 5:
  access denied). Kill the old process or use `cargo check` for type-checking only.
- `tauri::generate_context!()` requires `../dist` to exist. Create a placeholder
  directory if the frontend hasn't been built yet.

### Warnings (pre-existing, not from this PR)
- `error.rs:78` — unnecessary parentheses around `&(dyn std::error::Error)`
- `SessionHandle` fields `session_id`, `host_addr` — read by future SFTP/telemetry code
- Telemetry/keystore stubs — dead code from PROMPT #5/#6

## Testing against a real host

### Quick test with WSL
```bash
# In WSL, start sshd:
sudo service ssh start
# note the IP (usually 172.x.x.x from Windows)
hostname -I
```

Then in the TAEKKANG app:
1. Add host: address = WSL IP, port = 22, user = your WSL user, auth = key
2. Ensure `~/.ssh/id_ed25519.pub` is in WSL's `~/.ssh/authorized_keys`
3. Click connect → should see `session://status` "connecting" → "connected"
4. Type in terminal → output appears via `pty://data` events

### Docker alternative
```bash
docker run -d -p 2222:22 --name test-ssh lscr.io/linuxserver/openssh-server:latest \
  -e PUBLIC_KEY="$(cat ~/.ssh/id_ed25519.pub)" \
  -e USER_NAME=testuser
```
Connect to `localhost:2222` with key auth.
