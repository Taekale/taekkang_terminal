import { useEffect, useRef } from "react";

// OSS. xterm.js bound to a live PTY over Tauri events.
export function TerminalView() {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // TODO(antigravity): PROMPT #2 — mount xterm.js + FitAddon here,
    // subscribe to events.onPtyData, send keystrokes via session.write,
    // handle resize -> session.resize, apply mint cursor + Xid/NVRM highlighting.
  }, []);

  return (
    <main className="min-w-0 bg-bg">
      <div ref={ref} className="h-full w-full p-2 font-mono text-sm" />
    </main>
  );
}
