import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Host, FileEntry, GpuSample, XidAlert, SessionStatus } from "@/types";

// Thin typed layer over the Rust command surface. One function per command
// so the whole IPC contract is visible in one file.

export const hosts = {
  list: () => invoke<Host[]>("host_list"),
  upsert: (h: Host) => invoke<Host>("host_upsert", { host: h }),
  remove: (id: string) => invoke<void>("host_remove", { id }),
};

export const session = {
  open: (hostId: string) => invoke<{ sessionId: string }>("session_open", { hostId }),
  close: (sessionId: string) => invoke<void>("session_close", { sessionId }),
  write: (sessionId: string, data: string) => invoke<void>("pty_write", { sessionId, data }),
  resize: (sessionId: string, cols: number, rows: number) =>
    invoke<void>("pty_resize", { sessionId, cols, rows }),
};

export const sftp = {
  list: (sessionId: string, path: string) =>
    invoke<FileEntry[]>("sftp_list", { sessionId, path }),
  // transfer emits progress events; see events.transfer below
};

export const telemetry = {
  start: (sessionId: string, intervalMs = 2000) =>
    invoke<void>("telemetry_start", { sessionId, intervalMs }),
  stop: (sessionId: string) => invoke<void>("telemetry_stop", { sessionId }),
};

// Event streams (core -> FE)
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
