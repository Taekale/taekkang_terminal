import { Component, type ReactNode } from "react";
import { log, copyDiagnostics } from "@/lib/logger";

interface Props { children: ReactNode }
interface State { crashed: boolean; message?: string }

// Catches render-time crashes so a broken pane doesn't take down the app
// silently. Logs a diagnostic block and offers a one-click copy for Claude.
export class ErrorBoundary extends Component<Props, State> {
  state: State = { crashed: false };

  static getDerivedStateFromError(err: Error): State {
    return { crashed: true, message: err.message };
  }

  componentDidCatch(err: Error, info: { componentStack: string }) {
    log.error("boundary", "render", err.message, {
      causedBy: [String(info.componentStack).trim().split("\n")[0]?.trim() ?? "unknown component"],
      hint: "a React pane crashed while rendering — copy diagnostics and send to Claude",
    });
  }

  render() {
    if (!this.state.crashed) return this.props.children;
    return (
      <div className="flex h-full flex-col items-center justify-center gap-4 bg-bg p-8 text-center">
        <div className="text-[var(--danger)]">Something in the UI crashed.</div>
        <div className="max-w-md text-sm text-[var(--text-dim)]">
          {this.state.message ?? "Unknown render error."} The details are in the log.
        </div>
        <button
          className="rounded-[var(--radius)] border border-mint px-3 py-1.5 text-sm text-mint hover:bg-[var(--surface-hi)]"
          onClick={() => navigator.clipboard?.writeText(copyDiagnostics())}
        >
          Copy diagnostics
        </button>
      </div>
    );
  }
}
