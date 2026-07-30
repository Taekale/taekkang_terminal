// Frontend logger — mirrors the Rust `Diag` (src-tauri/src/error.rs) so a
// frontend error and a backend error look IDENTICAL when pasted to Claude.
// Keeps a ring buffer of recent diagnostics and can dump them for copy-paste.

export type Level = "error" | "warn" | "info" | "debug";

export interface Diag {
  tag: "TAEKKANG";
  level: Level;
  module: string; // "ui", "ipc", "terminal", "boundary", ...
  op: string;
  ctx?: Record<string, string>;
  error?: string;
  causedBy?: string[];
  hint?: string;
  time: string; // ISO
}

const BUFFER: Diag[] = [];
const MAX = 200;

/** Render the shared diagnostic block — same shape as the Rust side. */
export function renderBlock(d: Diag): string {
  const rows: string[] = [];
  rows.push(`┌─ [${d.tag} ${d.level}] ${d.module} · ${d.op}`);
  for (const [k, v] of Object.entries(d.ctx ?? {})) {
    rows.push(`│ ${k.padEnd(8)} ${v}`);
  }
  if (d.error) rows.push(`│ ${"error".padEnd(8)} ${d.error}`);
  for (const c of d.causedBy ?? []) rows.push(`│ ${"cause".padEnd(8)} ← ${c}`);
  if (d.hint) rows.push(`│ ${"hint".padEnd(8)} ${d.hint}`);
  rows.push(`│ ${"time".padEnd(8)} ${d.time}`);
  rows.push("└─");
  return rows.join("\n");
}

function push(d: Diag) {
  BUFFER.push(d);
  if (BUFFER.length > MAX) BUFFER.shift();
  const block = "\n" + renderBlock(d);
  if (d.level === "error") console.error(block);
  else if (d.level === "warn") console.warn(block);
  else console.log(block);
}

export const log = {
  error(module: string, op: string, error: string, extra?: Partial<Diag>) {
    push({ tag: "TAEKKANG", level: "error", module, op, error, time: new Date().toISOString(), ...extra });
  },
  warn(module: string, op: string, error: string, extra?: Partial<Diag>) {
    push({ tag: "TAEKKANG", level: "warn", module, op, error, time: new Date().toISOString(), ...extra });
  },
  info(module: string, op: string, msg: string, extra?: Partial<Diag>) {
    push({ tag: "TAEKKANG", level: "info", module, op, error: msg, time: new Date().toISOString(), ...extra });
  },
};

/**
 * Dump recent diagnostics as one pasteable text blob. Wire this to a
 * "Copy diagnostics" button — the output is meant to be pasted straight to
 * Claude. Includes the log-file path so backend logs can be grabbed too.
 */
export function copyDiagnostics(): string {
  const header =
    "=== TAEKKANG diagnostics (paste this to Claude) ===\n" +
    `generated ${new Date().toISOString()}\n` +
    "backend log file: <OS data dir>/taekkang/logs/taekkang.log\n" +
    `recent frontend diagnostics (${BUFFER.length}):\n`;
  const body = BUFFER.map(renderBlock).join("\n\n");
  return `${header}\n${body || "(none)"}`;
}

/** Install global handlers so nothing fails silently. Call once at startup. */
export function installGlobalHandlers() {
  window.addEventListener("error", (e) => {
    log.error("ui", "window.onerror", e.message, {
      ctx: { source: `${e.filename}:${e.lineno}:${e.colno}` },
      causedBy: e.error?.stack ? [String(e.error.stack).split("\n")[0]] : undefined,
    });
  });
  window.addEventListener("unhandledrejection", (e) => {
    const reason = e.reason;
    log.error("ui", "unhandledRejection", String(reason?.message ?? reason), {
      causedBy: reason?.stack ? [String(reason.stack).split("\n")[0]] : undefined,
    });
  });
  log.info("ui", "startup", "global error handlers installed");
}
