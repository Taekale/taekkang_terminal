import { useEffect } from "react";
import { Sidebar } from "./components/Sidebar/Sidebar";
import { TerminalView } from "./components/Terminal/TerminalView";
import { GpuDashboard } from "./components/GpuDashboard/GpuDashboard";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { installGlobalHandlers } from "./lib/logger";

export default function App() {
  useEffect(() => { installGlobalHandlers(); }, []);
  return (
    <ErrorBoundary>
      {/* h-screen + overflow-hidden = the grid row can NEVER grow past the viewport */}
      <div className="grid h-screen grid-cols-[220px_1fr_320px] overflow-hidden bg-bg text-[var(--text)]">
        <div className="min-h-0 overflow-y-auto overflow-x-hidden"><Sidebar /></div>
        <div className="min-h-0 min-w-0 overflow-hidden"><TerminalView /></div>
        <div className="min-h-0 overflow-y-auto"><GpuDashboard /></div>
      </div>
    </ErrorBoundary>
  );
}
