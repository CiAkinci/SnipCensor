import type { ReactNode } from "react";

export function Switch({ on, set, label, disabled }: { on: boolean; set: (on: boolean) => void; label: string; disabled?: boolean }) {
  return (
    <button type="button" className="switch" role="switch" aria-checked={on} aria-label={label} disabled={disabled} onClick={() => set(!on)}>
      <span />
    </button>
  );
}

export function Row({ title, hint, children }: { title: ReactNode; hint?: ReactNode; children?: ReactNode }) {
  return (
    <div className="row">
      <div><div className="row-title">{title}</div>{hint && <div className="hint">{hint}</div>}</div>
      {children && <div className="row-end">{children}</div>}
    </div>
  );
}

const mac = navigator.userAgent.includes("Mac");
const names: Record<string, string> = mac
  ? { CmdOrCtrl: "⌘", Ctrl: "⌃", Alt: "⌥", Shift: "⇧" }
  : { CmdOrCtrl: "Ctrl" };

export const Keys = ({ combo }: { combo: string }) => (
  <span className="keys">{combo.split("+").filter(Boolean).map((k) => <kbd key={k}>{names[k] ?? k}</kbd>)}</span>
);
