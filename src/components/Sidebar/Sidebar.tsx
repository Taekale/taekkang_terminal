import { useEffect, useState } from "react";
import { hosts } from "@/lib/ipc";
import type { Host } from "@/types";

// OSS. Host list + connect. Mint dot = connected, red = error.
export function Sidebar() {
  const [list, setList] = useState<Host[]>([]);
  useEffect(() => { hosts.list().then(setList).catch(() => setList([])); }, []);

  // TODO(antigravity): PROMPT #4 — full host CRUD form + connect flow,
  // status dots wired to session://status events, keyboard host-switch.
  return (
    <aside className="flex flex-col gap-1 border-r border-[var(--border)] bg-surface p-3">
      <div className="mb-2 text-xs uppercase tracking-widest text-[var(--text-dim)]">Hosts</div>
      {list.length === 0 && (
        <div className="text-sm text-[var(--text-dim)]">No hosts yet. Add one to connect.</div>
      )}
      {list.map((h) => (
        <button key={h.id} className="rounded-[var(--radius)] px-2 py-1.5 text-left text-sm hover:bg-[var(--surface-hi)]">
          <span className="status-idle mr-2">●</span>{h.label}
        </button>
      ))}
    </aside>
  );
}
