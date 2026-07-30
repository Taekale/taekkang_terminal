import { useEffect, useState } from "react";
import { hosts, session, events } from "@/lib/ipc";
import { setActiveSession } from "@/lib/activeSession";
import { log } from "@/lib/logger";
import type { Host, SessionStatus } from "@/types";

const EMPTY: Host = { id: "", label: "", address: "", port: 22, user: "", authKind: "password" };

// OSS. Host list + add/connect. Mint dot = connected, red = error.
// TODO(antigravity): PROMPT #4 polish — edit host, keyboard host-switch,
// secret entry (password / key file) wired to the keystore (PROMPT #5).
export function Sidebar() {
  const [list, setList] = useState<Host[]>([]);
  const [status, setStatus] = useState<Record<string, SessionStatus>>({});
  const [adding, setAdding] = useState(false);
  const [form, setForm] = useState<Host>(EMPTY);

  const refresh = () => hosts.list().then(setList).catch(() => setList([]));
  useEffect(() => { refresh(); }, []);
  useEffect(() => {
    const un = events.onStatus((p) => setStatus((s) => ({ ...s, [p.sessionId]: p.status })));
    return () => { un.then((f) => f()); };
  }, []);

  const save = async () => {
    if (!form.label || !form.address || !form.user) return;
    try {
      await hosts.upsert(form);
      setForm(EMPTY);
      setAdding(false);
      refresh();
    } catch { /* diag already logged by the ipc layer */ }
  };

  const connect = async (h: Host) => {
    setStatus((s) => ({ ...s, [h.id]: "connecting" }));
    try {
      const { sessionId } = await session.open(h.id);
      setStatus((s) => ({ ...s, [h.id]: "connected" }));
      setActiveSession(sessionId); // terminal switches to the live PTY
    } catch {
      // expected until PROMPT #1 lands — the diagnostic block is in the console
      setStatus((s) => ({ ...s, [h.id]: "error" }));
      log.info("sidebar", "connect", `connect attempt failed for ${h.label} (see diagnostic above)`);
    }
  };

  const remove = async (h: Host) => { await hosts.remove(h.id); refresh(); };

  const dot = (s?: SessionStatus) =>
    s === "connected" ? "status-connected" : s === "error" ? "status-error"
    : s === "connecting" ? "text-purple" : "status-idle";

  return (
    <aside className="flex h-full flex-col gap-1 overflow-x-hidden border-r border-[var(--border)] bg-surface p-3">
      <div className="mb-2 flex items-center justify-between">
        <span className="text-xs uppercase tracking-widest text-[var(--text-dim)]">Hosts</span>
        <button className="text-mint hover:opacity-80" title="Add host"
          onClick={() => { setAdding((a) => !a); setForm(EMPTY); }}>
          {adding ? "×" : "+"}
        </button>
      </div>

      {adding && (
        <div className="mb-3 flex flex-col gap-2 rounded-[var(--radius)] bg-[var(--surface-hi)] p-3">
          <Field label="Label" value={form.label} onChange={(v) => setForm({ ...form, label: v })} placeholder="dgx-box" />
          <Field label="Address" value={form.address} onChange={(v) => setForm({ ...form, address: v })} placeholder="10.0.0.5" />
          <div className="flex gap-2">
            <Field label="User" value={form.user} onChange={(v) => setForm({ ...form, user: v })} placeholder="taek" />
            <Field label="Port" value={String(form.port)} onChange={(v) => setForm({ ...form, port: Number(v) || 22 })} width="w-14 shrink-0" />
          </div>
          <label className="text-[10px] uppercase tracking-wider text-[var(--text-dim)]">Auth</label>
          <div className="flex gap-2">
            {(["password", "key"] as const).map((k) => (
              <button key={k}
                className={`flex-1 rounded-[var(--radius)] border px-2 py-1 text-xs ${
                  form.authKind === k ? "border-mint text-mint" : "border-[var(--border)] text-[var(--text-dim)]"}`}
                onClick={() => setForm({ ...form, authKind: k })}>
                {k}
              </button>
            ))}
          </div>
          <button
            className="mt-1 rounded-[var(--radius)] bg-mint px-3 py-1.5 text-sm font-medium text-bg disabled:opacity-40"
            disabled={!form.label || !form.address || !form.user} onClick={save}>
            Save host
          </button>
        </div>
      )}

      {list.length === 0 && !adding && (
        <div className="text-sm text-[var(--text-dim)]">No hosts yet. Tap + to add one.</div>
      )}

      {list.map((h) => (
        <div key={h.id} className="group flex items-center rounded-[var(--radius)] hover:bg-[var(--surface-hi)]">
          <button className="min-w-0 flex-1 truncate px-2 py-1.5 text-left text-sm" onClick={() => connect(h)}
            title={`${h.user}@${h.address}:${h.port}`}>
            <span className={`mr-2 ${dot(status[h.id])}`}>●</span>{h.label}
          </button>
          <button className="px-2 text-[var(--text-dim)] opacity-0 hover:text-[var(--danger)] group-hover:opacity-100"
            title="Remove" onClick={() => remove(h)}>×</button>
        </div>
      ))}
    </aside>
  );
}

function Field(props: { label: string; value: string; onChange: (v: string) => void; placeholder?: string; width?: string }) {
  return (
    <div className={`flex min-w-0 flex-col gap-1 ${props.width ?? "flex-1"}`}>
      <label className="text-[10px] uppercase tracking-wider text-[var(--text-dim)]">{props.label}</label>
      <input
        className="w-full min-w-0 rounded-[var(--radius)] border border-[var(--border)] bg-bg px-2 py-1 text-sm outline-none focus:border-mint"
        value={props.value} placeholder={props.placeholder}
        onChange={(e) => props.onChange(e.target.value)} />
    </div>
  );
}
