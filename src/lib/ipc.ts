import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Host, FileEntry, GpuSample, XidAlert, SessionStatus } from "@/types";
import { log, type Diag } from "./logger";

// Thin typed layer over the Rust command surface. Every call goes through
// `call()`, which parses a Rust Diag on failure and logs it in the shared
// block format — so backend and frontend errors are indistinguishable when
// pasted to Claude.
async function call<T>(op: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(op, args);
  } catch (raw) {
    // Rust returns a serialized Diag for AppResult errors; anything else is a
    // plain string or Error. Normalize both into a logged Diag, then rethrow.
    const d = asDiag(raw, op);
    log.error(d.module, d.op, d.error ?? "unknown error", {
      ctx: d.ctx,
      causedBy: d.causedBy,
      hint: d.hint,
    });
    throw d;
  }
}

function asDiag(raw: unknown, op: string): Diag {
  if (raw && typeof raw === "object" && (raw as any).tag === "TAEKKANG") {
    // Rust Diag (snake_case caused_by -> camelCase)
    const r = raw as any;
    return {
      tag: "TAEKKANG",
      level: "error",
      module: r.module ?? "ipc",
      op: r.op ?? op,
      ctx: r.ctx,
      error: r.error,
      causedBy: r.caused_by ?? r.causedBy,
      hint: r.hint,
      time: r.time ?? new Date().toISOString(),
    };
  }
  const msg = raw instanceof Error ? raw.message : String(raw);
  return {
    tag: "TAEKKANG",
    level: "error",
    module: "ipc",
    op,
    error: msg,
    time: new Date().toISOString(),
  };
}

export const hosts = {
  list: () => call<Host[]>("host_list"),
  upsert: (h: Host) => call<Host>("host_upsert", { host: h }),
  remove: (id: string) => call<void>("host_remove", { id }),
};

export const session = {
  open: (hostId: string) => call<{ sessionId: string }>("session_open", { hostId }),
  close: (sessionId: string) => call<void>("session_close", { sessionId }),
  write: (sessionId: string, data: string) => call<void>("pty_write", { sessionId, data }),
  resize: (sessionId: string, cols: number, rows: number) =>
    call<void>("pty_resize", { sessionId, cols, rows }),
};

export const sftp = {
  list: (sessionId: string, path: string) => call<FileEntry[]>("sftp_list", { sessionId, path }),
};

export const telemetry = {
  start: (sessionId: string, intervalMs = 2000) =>
    call<void>("telemetry_start", { sessionId, intervalMs }),
  stop: (sessionId: string) => call<void>("telemetry_stop", { sessionId }),
};

export const events = {
  onPtyData: (cb: (p: { sessionId: string; data: string }) => void) =>
    listen<{ sessionId: string; data: string }>("pty://data", (e) => cb(e.payload)),
  onTelemetry: (cb: (p: { sessionId: string; gpus: GpuSample[] }) => void) =>
    listen<{ sessionId: string; gpus: GpuSample[] }>("telemetry://sample", (e) => cb(e.payload)),
  onXid: (cb: (a: XidAlert) => void) =>
    listen<XidAlert>("alert://xid", (e) => cb(e.payload)),
  onStatus: (cb: (p: { sessionId: string; status: SessionStatus }) => void) =>
    listen<{ sessionId: string; status: SessionStatus }>("session://status", (e) => cb(e.payload)),
};
