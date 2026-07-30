# Roadmap

Open-core is a distribution-first bet: give the core away, earn once users accumulate. Referral revenue fills the gap while the subscription base builds, because it works even in the free-only phase.

## Month 1–2 — Open core, no monetization
Ship a clean, standalone MIT app (see [OSS_CORE_SPEC.md](OSS_CORE_SPEC.md)). Launch on GitHub, Show HN, Product Hunt, r/LocalLLaMA, DGX/RTX Spark communities. **Goal: stars, users, validation — not revenue.**

## Month 2–4 — First paid hook + referral
- Thin backend: entitlement service + push-alert relay.
- **First Pro feature: push alerts** ("job died", "GPU idle N min · ~$X burned") to phone.
- **Referral integration:** "spin up an instance" via RunPod/Vast referral links — earns on free users' cloud spend too. Position honestly: we cut waste; when you need more GPU, it's one click here.

## Month 4–6 — Recurring layer
- E2E-encrypted sync across devices.
- Multi-server / multi-cloud **cost & idle-waste dashboard** ("where is my GPU money going").
- Price Pro as "pays for itself": ~$8/mo < the rental hours idle-detection saves.

## Later
- Mobile app (Tauri mobile) — receive alerts, quick triage on the go.
- Team tier (shared vault, fleet view) — only once solo bandwidth allows support.

## Guardrails
- Never paywall something previously free.
- Never become a time-series-DB company: history stays on-device, backend stays thin.
