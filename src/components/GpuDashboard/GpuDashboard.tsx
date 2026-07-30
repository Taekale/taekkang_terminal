import { useEffect, useState } from "react";
import { events } from "@/lib/ipc";
import type { GpuSample } from "@/types";

// OSS. One card per GPU, live via telemetry://sample. Local only.
export function GpuDashboard() {
  const [gpus, setGpus] = useState<GpuSample[]>([]);
  useEffect(() => {
    const un = events.onTelemetry((p) => setGpus(p.gpus));
    return () => { un.then((f) => f()); };
  }, []);

  // TODO(antigravity): PROMPT #3 — sparklines from a ring buffer,
  // temp/power color thresholds, idle-highlight, Xid popup on alert://xid.
  return (
    <aside className="flex flex-col gap-3 border-l border-[var(--border)] bg-surface p-3">
      <div className="text-xs uppercase tracking-widest text-[var(--text-dim)]">GPU</div>
      {gpus.length === 0 && (
        <div className="text-sm text-[var(--text-dim)]">Waiting for telemetry…</div>
      )}
      {gpus.map((g) => (
        <div key={g.index} className="rounded-[var(--radius)] bg-[var(--surface-hi)] p-3">
          <div className="mb-1 flex justify-between text-sm">
            <span>#{g.index} {g.name}</span>
            <span className="text-mint">{g.utilPct}%</span>
          </div>
          <div className="text-xs text-[var(--text-dim)]">
            {g.memUsedMb}/{g.memTotalMb} MB · {g.tempC}°C · {g.powerW} W
          </div>
        </div>
      ))}
    </aside>
  );
}
