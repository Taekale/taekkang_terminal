import { useEffect, useRef } from "react";
import { Terminal } from "@xterm/xterm";
import { FitAddon } from "@xterm/addon-fit";
import "@xterm/xterm/css/xterm.css";
import { session as ssh, events } from "@/lib/ipc";
import { useActiveSession } from "@/lib/activeSession";
import { log } from "@/lib/logger";

// OSS. Two modes on ONE terminal instance:
//   - no active session  -> local echo preview (so the pane is alive offline)
//   - active session      -> live PTY: keystrokes -> session.write,
//                            remote bytes (pty://data) -> term.write,
//                            fit -> session.resize
// The moment PROMPT #1 makes session.open return an id, this flips to live
// automatically — no further frontend work needed.
export function TerminalView() {
  const ref = useRef<HTMLDivElement>(null);
  const termRef = useRef<Terminal | null>(null);
  const sessionId = useActiveSession();
  const sessionRef = useRef<string | null>(null);
  sessionRef.current = sessionId; // always current inside stable callbacks

  // create the terminal once
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.innerHTML = ""; // clear StrictMode ghost DOM

    const term = new Terminal({
      fontFamily: '"JetBrains Mono", "SF Mono", ui-monospace, monospace',
      fontSize: 13, cursorBlink: true, scrollback: 1000,
      theme: {
        background: "#121214", foreground: "#e6e6ea",
        cursor: "#00FFCC", cursorAccent: "#121214",
        selectionBackground: "#7B2CBF55",
      },
    });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(el);
    termRef.current = term;

    let raf = 0;
    const safeFit = () => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() => {
        if (el.clientWidth > 0 && el.clientHeight > 0) {
          try { fit.fit(); } catch {}
          const id = sessionRef.current;
          if (id) ssh.resize(id, term.cols, term.rows).catch(() => {});
        }
      });
    };
    safeFit();

    term.writeln("\x1b[38;2;0;255;204mTAEKKANG Terminal\x1b[0m  \x1b[38;2;138;138;148m— local preview\x1b[0m");
    term.writeln("\x1b[38;2;138;138;148mNo SSH session yet. Add a host to connect.\x1b[0m");
    term.write("\r\n$ ");

    const onData = term.onData((d) => {
      const id = sessionRef.current;
      if (id) {
        ssh.write(id, d).catch(() => {}); // live: forward to remote PTY
      } else {
        if (d === "\r") term.write("\r\n$ "); // preview: local echo
        else if (d === "\u007f") term.write("\b \b");
        else term.write(d);
      }
    });

    // stream remote output for whichever session is active
    const unlisten = events.onPtyData((p) => {
      if (p.sessionId === sessionRef.current) term.write(p.data);
    });

    const ro = new ResizeObserver(safeFit);
    ro.observe(el);
    log.info("terminal", "mount", "xterm mounted");

    return () => {
      cancelAnimationFrame(raf);
      ro.disconnect();
      onData.dispose();
      unlisten.then((f) => f());
      term.dispose();
      termRef.current = null;
    };
  }, []);

  // when a session becomes active, reset the view and sync the remote PTY size
  useEffect(() => {
    const term = termRef.current;
    if (!term || !sessionId) return;
    term.reset();
    term.writeln(`\x1b[38;2;0;255;204mConnected\x1b[0m \x1b[38;2;138;138;148m(${sessionId})\x1b[0m`);
    ssh.resize(sessionId, term.cols, term.rows).catch(() => {});
  }, [sessionId]);

  return (
    <main className="h-full min-h-0 min-w-0 overflow-hidden bg-bg">
      <div ref={ref} className="h-full w-full min-h-0 p-2" />
    </main>
  );
}
