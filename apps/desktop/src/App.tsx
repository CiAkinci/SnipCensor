import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api, type Session, type Settings as Prefs, type Snapshot } from "./api";
import { Editor } from "./Editor";
import { Home } from "./Home";
import { I18n, pick, translate, type Key } from "./i18n";
import { Icon, Logo } from "./icons";
import { Settings } from "./Settings";
import { Wizard } from "./Wizard";

export function App() {
  const [snap, setSnap] = useState<Snapshot | null>(null);
  const [view, setView] = useState<"main" | "settings">("main");
  const [current, setCurrent] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState(false);
  const [dragging, setDragging] = useState(false);
  const known = useRef(new Set<number>());

  const refresh = useCallback(async () => {
    const next = await api.state();
    setSnap(next);
    // Bring a new image to the front, unless one is already being reviewed.
    const fresh = next.sessions.filter((s) => !known.current.has(s.id));
    known.current = new Set(next.sessions.map((s) => s.id));
    setCurrent((cur) => {
      const open = next.sessions.some((s) => s.id === cur);
      const asked = fresh.findLast((s) => s.source !== "clipboard" && s.source !== "folder");
      if (asked) return asked.id;
      return open ? cur : (fresh.at(-1)?.id ?? null);
    });
    if (fresh.length) setView("main");
  }, []);

  useEffect(() => {
    void refresh();
    const off = [api.onChanged(() => void refresh()), api.onProblem((m) => setError(m))];
    return () => off.forEach((p) => void p.then((f) => f()));
  }, [refresh]);

  const locale = pick(snap?.settings.locale ?? "");
  const t = useMemo(() => translate(locale), [locale]);
  useEffect(() => void (document.documentElement.lang = locale), [locale]);
  useEffect(() => void document.documentElement.classList.toggle("mac", snap?.features.os === "macos"), [snap?.features.os]);

  const run = useCallback((job: Promise<unknown>) => {
    setError(null);
    job.catch((e) => setError(String(e)));
  }, []);

  const importFile = useCallback(async (file: File | undefined) => {
    if (!file) return;
    if (!/^image\/(png|jpeg)$/.test(file.type)) return setError(t("err.type"));
    run(file.arrayBuffer().then((b) => api.importImage(new Uint8Array(b))));
  }, [run, t]);

  useEffect(() => {
    const over = (e: DragEvent) => {
      e.preventDefault();
      setDragging(true);
    };
    const leave = (e: DragEvent) => e.relatedTarget === null && setDragging(false);
    const drop = (e: DragEvent) => {
      e.preventDefault();
      setDragging(false);
      void importFile(e.dataTransfer?.files[0]);
    };
    const key = (e: KeyboardEvent) => {
      const typing = (e.target as HTMLElement).closest("input, textarea, select");
      if (!(e.metaKey || e.ctrlKey) || typing) return;
      if (e.key === "v") run(api.paste());
      else if (e.key === "o") run(api.choose());
      else if (e.key === ",") setView("settings");
      else return;
      e.preventDefault();
    };
    window.addEventListener("dragover", over);
    window.addEventListener("dragleave", leave);
    window.addEventListener("drop", drop);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("dragover", over);
      window.removeEventListener("dragleave", leave);
      window.removeEventListener("drop", drop);
      window.removeEventListener("keydown", key);
    };
  }, [importFile, run]);

  if (!snap) return null;

  const update = (patch: Partial<Prefs>) => run(api.update({ ...snap.settings, ...patch }));
  const session = snap.sessions.find((s) => s.id === current);
  const status = done && session ? ({ key: "status.done", kind: "done" } as const) : statusOf(snap, session);

  return (
    <I18n value={t}>
      {!snap.settings.onboarded ? (
        <Wizard snap={snap} update={update} run={run} />
      ) : (
        <div className="app">
          <header className="top" data-tauri-drag-region>
            {view === "settings" || session ? (
              <button className="ghost" onClick={() => (view === "settings" ? setView("main") : setCurrent(null))}>
                <Icon name="back" /> {view === "settings" ? t("nav.back") : t("nav.home")}
              </button>
            ) : (
              <span className="brand"><Logo /> SnipCensor</span>
            )}
            {view === "main" && snap.sessions.length > 1 && (
              <nav className="queue" aria-label={t("home.waiting")}>
                {snap.sessions.map((s) => (
                  <button key={s.id} aria-current={s.id === current} className={s.state} onClick={() => setCurrent(s.id)}>
                    {t(`source.${s.source}`)}
                    {s.state === "ready" && <b>{s.report.regions.length}</b>}
                  </button>
                ))}
              </nav>
            )}
            <span className="spacer" data-tauri-drag-region />
            <span className={`pill ${status.kind}`} role="status">{t(status.key)}</span>
            {(snap.settings.watch_folders || snap.settings.watch_clipboard) && (
              <button className="icon" title={t(snap.paused ? "nav.resume" : "nav.pause")} aria-label={t(snap.paused ? "nav.resume" : "nav.pause")} onClick={() => run(api.pause(!snap.paused))}>
                <Icon name={snap.paused ? "play" : "pause"} />
              </button>
            )}
            {view !== "settings" && (
              <button className="icon" title={t("nav.settings")} aria-label={t("nav.settings")} onClick={() => setView("settings")}>
                <Icon name="settings" />
              </button>
            )}
          </header>
          {error && (
            <div className="banner" role="alert">
              <Icon name="alert" /> <span>{error}</span>
              <button className="icon" aria-label={t("editor.cancel")} onClick={() => setError(null)}><Icon name="close" size={14} /></button>
            </div>
          )}
          {view === "settings" ? (
            <Settings snap={snap} update={update} run={run} />
          ) : session ? (
            <Editor key={session.id} session={session} settings={snap.settings} onError={setError} onDone={setDone} />
          ) : (
            <Home snap={snap} update={update} run={run} open={setCurrent} />
          )}
          {dragging && <div className="drop-veil"><span>{t("home.drop")}</span></div>}
        </div>
      )}
    </I18n>
  );
}

function statusOf(snap: Snapshot, session: Session | undefined): { key: Key; kind: string } {
  const p = snap.problems;
  if (session?.state === "failed" || !snap.ocr_ready || p.folder || p.permission) return { key: "status.error", kind: "bad" };
  if (session?.state === "scanning") return { key: "status.scanning", kind: "busy" };
  if (session) return { key: "status.review", kind: "review" };
  if (snap.paused) return { key: "status.paused", kind: "off" };
  if (snap.settings.watch_folders || snap.settings.watch_clipboard) return { key: "status.watching", kind: "on" };
  return { key: "status.ready", kind: "on" };
}
