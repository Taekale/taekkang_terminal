import { useEffect } from "react";
import { Sidebar } from "./components/Sidebar/Sidebar";
import { TerminalView } from "./components/Terminal/TerminalView";
import { GpuDashboard } from "./components/GpuDashboard/GpuDashboard";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { installGlobalHandlers } from "./lib/logger";

/**
 * App shell — borderless three-pane minimalist layout:
 *   [ sidebar: hosts ] [ terminal ] [ GPU dashboard ]
 * All three panes are OPEN CORE. No account required to run this.
 */
export default function App() {
  useEffect(() => { installGlobalHandlers(); }, []);
  return (
    <ErrorBoundary>
      <div className="grid h-full grid-cols-[220px_1fr_320px] bg-bg text-[var(--text)]">
        <Sidebar />
        <TerminalView />
        <GpuDashboard />
      </div>
    </ErrorBoundary>
  );
}
