import { useSyncExternalStore } from "react";

// The one session the terminal is currently bound to. Sidebar sets it on a
// successful connect; TerminalView reads it to switch from local preview to a
// live PTY. Kept deliberately tiny — a full session manager (multiple tabs)
// is a later concern.
let active: string | null = null;
const subs = new Set<() => void>();

export function setActiveSession(id: string | null) {
  active = id;
  subs.forEach((f) => f());
}
export function getActiveSession() {
  return active;
}
export function useActiveSession() {
  return useSyncExternalStore(
    (cb) => { subs.add(cb); return () => subs.delete(cb); },
    () => active,
  );
}
