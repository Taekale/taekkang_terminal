// Shared types — mirror of Rust structs in src-tauri/src/commands.rs.
// Keep these in sync; they are the FE side of the IPC contract
// (see docs/OSS_CORE_SPEC.md#ipc-command-surface).

export type AuthKind = "password" | "key";

export interface Host {
  id: string; // empty on create; backend assigns
  label: string;
  address: string;
  port: number;
  user: string;
  authKind: AuthKind;
  keyRef?: string;
}

export type SessionStatus = "disconnected" | "connecting" | "connected" | "error";

export interface FileEntry {
  name: string;
  path: string;
  isDir: boolean;
  size: number;
  modified: number; // unix seconds
}

export interface GpuProcess {
  pid: number;
  name: string;
  usedMemMb: number;
}

export interface GpuSample {
  index: number;
  name: string;
  utilPct: number;
  memUsedMb: number;
  memTotalMb: number;
  tempC: number;
  powerW: number;
  processes: GpuProcess[];
}

// Xid alert — SAME shape is reused by the Pro push relay in v0.2.
// Design it once here so nothing needs reshaping later.
export interface XidAlert {
  sessionId: string;
  gpuIndex: number;
  xid: number;
  meaning: string;
  pid?: number;
  ts: number;
}
