# Architecture

This document draws the single most important line in the project: **what is open source and free, and what is the paid hosted service** — and explains why the line sits where it does.

## The one-sentence rule

> **What works at your desk is open. What works while you're away, or across many machines, is the service.**

Everything that a single desktop app can do completely on its own — connect, transfer, watch this machine's GPUs — is open-source core. Everything that fundamentally requires an always-on server, or that ties multiple machines/accounts together, is the closed Pro backend. This isn't an arbitrary feature split; it's a *capability* split, which is what makes the boundary defensible (see [below](#why-the-paywall-lives-on-the-server)).

## Open / closed separation

```mermaid
flowchart TB
    subgraph OSS["🟢 OPEN CORE — MIT, free forever (the TAEKKANG desktop app)"]
        direction TB
        subgraph FE["Frontend · TypeScript / React / Tailwind"]
            UI["Minimalist window & sidebar<br/>(borderless, theme engine)"]
            TERM["xterm.js terminal<br/>(interactive shell + log highlighting)"]
            DASH["Live GPU dashboard<br/>(util · VRAM · temp · power)"]
            HIST["On-device history view<br/>(local storage only)"]
        end
        subgraph BE["Backend core · Rust"]
            SSH["SSH / SFTP manager<br/>(russh)"]
            TEL["GPU telemetry worker<br/>(nvidia-smi / DCGM / Xid parser)"]
            KS["Local keystore<br/>(encrypted, device-only)"]
        end
        FE <-->|"Tauri IPC / events"| BE
    end

    subgraph PRO["🟣 CLOSED PRO BACKEND — hosted service, subscription"]
        direction TB
        RELAY["Push-alert relay<br/>(job died · idle · OOM · thermal · Xid → phone)"]
        SYNC["E2E-encrypted sync store<br/>(ciphertext only — zero-knowledge)"]
        COST["Cost / idle-waste engine<br/>(multi-server · multi-cloud aggregation)"]
        ENT["Entitlement / account service"]
    end

    subgraph PHONE["📱 TAEKKANG mobile (later)"]
        NOTIF["Push notifications"]
    end

    subgraph REMOTE["⚙️ Remote AI infra — GB10 / DGX OS / Linux GPU nodes"]
        HW["NVIDIA driver · FabricManager · DOCA"]
        COMPUTE["GPU cores · VRAM · NVLink / NVSwitch"]
    end

    BE -->|"SSH channel"| REMOTE
    HW --- COMPUTE

    %% opt-in bridges from the free app to the paid service
    BE -.->|"opt-in: emit alert events"| RELAY
    KS -.->|"opt-in: push ciphertext blob"| SYNC
    BE -.->|"opt-in: report metrics"| COST
    FE -.->|"account token"| ENT
    RELAY --> NOTIF

    classDef oss fill:#0d1f1a,stroke:#00FFCC,stroke-width:2px,color:#e6fff8;
    classDef pro fill:#1a0f24,stroke:#7B2CBF,stroke-width:2px,color:#f0e6ff;
    classDef ext fill:#18181C,stroke:#3a3a42,color:#c8c8d0;
    class OSS,FE,BE,UI,TERM,DASH,HIST,SSH,TEL,KS oss;
    class PRO,RELAY,SYNC,COST,ENT,PHONE,NOTIF pro;
    class REMOTE,HW,COMPUTE ext;
```

**Read the dotted arrows carefully.** The free app never *depends* on the Pro backend. Every bridge to the service is opt-in and only fires when the user has connected a TAEKKANG account. Uninstall the account and the app is still a complete, working SSH/SFTP/GPU client. That's the guarantee.

## Why the paywall lives on the server

Because the client is open source, anyone can read it. So a paywall implemented as `if (isPro)` in the frontend is patched out in five minutes. The capability split avoids this by construction:

- **You can't fake a push relay locally.** Getting a notification on your phone while your laptop is closed requires *our* always-on relay. Forking the client gets you nothing without it.
- **You can't aggregate across accounts from one device.** A "spend across all my GPU clouds" dashboard needs a service that holds those connections. Not reproducible client-side.
- **Sync needs a store.** E2E-encrypted sync needs somewhere to put the ciphertext.

So the value being sold genuinely lives behind our infrastructure, not behind a boolean. **Never move a feature behind a client-only flag** — if it can run fully offline, it belongs in the open core.

## Zero-knowledge, preserved

The local keystore is device-only and encrypted. Pro **sync** does not weaken that: the client encrypts blobs end-to-end and the server stores **ciphertext it cannot read**. We keep the zero-knowledge property *and* get something to monetize — the two aren't in tension when sync is E2E.

## Solo-operator cost discipline

A one-person project must not become a time-series-database company. Two rules keep hosting cost roughly flat as users grow:

1. **History stays on-device.** It's a desktop app — metric history lives in the user's local store, not our servers.
2. **The backend is thin:** a push relay, an E2E ciphertext blob store, and read-through cost aggregation. No mass metric ingestion, no per-user retention burden.

## The boundary is a promise

The fastest way to lose an open-source community is to relicense or paywall something that used to be free (see HashiCorp→OpenTofu, Elastic, Redis). Our commitment: **we add new paid features; we never subtract from the free core.** Anything shipped as open core stays open core.

## IPC contract

The frontend and Rust core talk over a small, typed set of Tauri commands. That surface is the real integration boundary inside the open core — keep it stable and mirror its types in [`src/types/`](../src/types). It is enumerated in [OSS_CORE_SPEC.md](OSS_CORE_SPEC.md#ipc-command-surface).
