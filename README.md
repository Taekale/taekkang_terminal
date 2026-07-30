<div align="center">

# TAEKKANG Terminal

**A minimalist SSH/SFTP workspace with live GPU telemetry, built for people who live on AI GPU boxes.**

`SSH` · `SFTP` · `Live GPU telemetry` · `Xid / NVRM detection` · Matte-black, mint-accented, zero clutter

[Quick start](#quick-start) · [What's free vs Pro](#whats-free-vs-pro) · [Architecture](docs/ARCHITECTURE.md) · [Debugging](docs/DEBUGGING.md) · [Roadmap](docs/ROADMAP.md) · [Contributing](#contributing)

</div>

---

## Why

`nvtop` shows you GPU load — but only while you're sitting at the terminal. DCGM + Grafana can watch a whole fleet — but you have to stand up a Prometheus stack to get there. There's nothing in between for the person who just SSHes into one or two GPU boxes and wants a clean, live view without building an observability platform.

TAEKKANG is that in-between. The client is fully open source and complete on its own: connect, transfer files, and watch your GPUs in real time. When you want the things a lone desktop app physically can't do — **an alert on your phone when a training job dies at 3am, sync across your machines, one dashboard across several servers and cloud accounts** — that's the hosted layer.

The rule we hold ourselves to: **what works at your desk is open and free forever. What works while you're away, or across many machines, is the paid layer.** We never take back something we gave you for free ([why](docs/ARCHITECTURE.md#the-boundary-is-a-promise)).

## What's free vs Pro

| | Open core (free, MIT) | Pro (hosted) |
|---|---|---|
| SSH sessions | ✅ | ✅ |
| SFTP file transfer | ✅ | ✅ |
| xterm.js terminal + log highlighting | ✅ | ✅ |
| Live GPU telemetry (util, VRAM, temp, power) | ✅ | ✅ |
| Xid / NVRM error detection + in-app popup | ✅ | ✅ |
| Local encrypted keystore | ✅ | ✅ |
| On-device history dashboard | ✅ | ✅ |
| **Push alerts to your phone** (job died, GPU idle, OOM, thermal, Xid) | — | ✅ |
| **Idle / cost-waste detection** ("GPU 3 idle 42 min · ~$2.10 burned") | — | ✅ |
| **E2E-encrypted sync** across your devices | — | ✅ |
| **Multi-server / multi-cloud unified dashboard** | — | ✅ |

> Pro features live on our backend on purpose — a local app can't push to your phone or aggregate across accounts while you're asleep. The paywall is the *service*, not a client flag. See [ARCHITECTURE.md](docs/ARCHITECTURE.md#why-the-paywall-lives-on-the-server).

## Quick start

> ⚠️ Pre-alpha. The scaffold builds; most modules are stubs with clear `TODO(antigravity)` markers. See [OSS Core Spec](docs/OSS_CORE_SPEC.md) for what "done" means for v0.1.

**Requirements:** [Rust](https://rustup.rs/) (stable), [Node 20+](https://nodejs.org/) + [pnpm](https://pnpm.io/), and the [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS.

```bash
git clone https://github.com/YOURNAME/taekkang-terminal.git
cd taekkang-terminal
pnpm install
pnpm tauri dev      # launches the desktop app in dev mode
```

## Tech stack

- **Shell:** [Tauri v2](https://v2.tauri.app/) (Rust core + web frontend, small binary, cross-platform, mobile-ready)
- **Frontend:** TypeScript · React · Tailwind CSS · [xterm.js](https://xtermjs.org/)
- **Backend core:** Rust — [russh](https://github.com/Eugeny/russh) (SSH/SFTP), a telemetry worker (nvidia-smi / DCGM / Xid parser), a local encrypted keystore
- **Crypto:** local zero-knowledge credential store; Pro sync is end-to-end encrypted (server stores ciphertext only)

## Design system

Matte black canvas, one mint action color, purple reserved for AI/security surfaces. Restraint is the point — no chrome, no clutter.

| Token | Hex | Use |
|---|---|---|
| `bg` | `#121214` | Canvas |
| `surface` | `#18181C` | Panels, sidebar |
| `mint` | `#00FFCC` | Cursor, active, success, primary action |
| `purple` | `#7B2CBF` | AI assistant, security, special zones |

Full tokens: [`src/styles/theme.css`](src/styles/theme.css).

## Repo layout

```
taekkang-terminal/
├── docs/
│   ├── ARCHITECTURE.md      # open/closed boundary + diagram (start here)
│   ├── OSS_CORE_SPEC.md     # v0.1 (month 1–2) feature spec — the "definition of done"
│   └── ROADMAP.md           # 6-month sequence
├── src/                     # frontend (React / TS / Tailwind / xterm.js)
│   ├── components/          # Terminal · Sidebar · GpuDashboard
│   ├── lib/ipc.ts           # typed wrappers over Tauri commands
│   ├── styles/theme.css     # design tokens
│   └── types/               # shared TS types (mirror Rust structs)
└── src-tauri/               # backend (Rust)
    └── src/
        ├── commands.rs      # Tauri command surface (the IPC contract)
        ├── ssh/             # russh SSH + SFTP
        ├── telemetry/       # nvidia-smi / DCGM / Xid parsing
        └── keystore/        # local encrypted credential store
```

## Contributing

The client is [MIT](LICENSE) and contributions are welcome. **All contributors sign our [CLA](CLA.md)** — it lets the project offer a hosted commercial layer while keeping the core open. Read it before your first PR; we can't merge without it.

Good first areas are marked `TODO(oss)` in the code and enumerated in [OSS_CORE_SPEC.md](docs/OSS_CORE_SPEC.md).

## License

Client: [MIT](LICENSE). The hosted Pro backend is a separate, closed-source service.
