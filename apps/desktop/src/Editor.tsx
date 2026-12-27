import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type PointerEvent as RPointer } from "react";
import { api, CATEGORIES, type Category, type Rect, type Region, type Session, type Settings } from "./api";
import { useT, type Key } from "./i18n";
import { Icon } from "./icons";
import * as m from "./model";
import { Switch } from "./ui";

type Phase =
  | { at: "edit" }
  | { at: "busy" }
  | { at: "leftovers"; regions: Region[]; target: "clipboard" | "file" }
  | { at: "unverified"; target: "clipboard" | "file" }
  | { at: "done"; target: "clipboard" | "file"; verified: boolean };

type Drag =
  | { kind: "draw"; from: { x: number; y: number }; box: Rect }
  | { kind: "move" | "resize"; id: string; index: number; from: { x: number; y: number }; start: Rect; box: Rect; corner?: m.Corner };

const LABEL: Record<Category, string> = {
  api_key: "API KEY", password: "SECRET", random_string: "TOKEN", email: "EMAIL", phone: "PHONE", card: "CARD",
  iban: "IBAN", ip_address: "IP", hostname: "HOST", user_path: "USER", custom: "CUSTOM",
};
const catKey = (c: Category | null): Key => (c ? `cat.${c}` : "cat.drawn");

type Props = { session: Session; settings: Settings; onError: (m: string | null) => void; onDone: (done: boolean) => void };

export function Editor({ session, settings, onError, onDone }: Props) {
  const t = useT();
  const { id, width, height } = session;
  const report = session.state === "ready" ? session.report : null;
  const [url, setUrl] = useState<string | null>(null);
  const [history, setHistory] = useState(() => m.start(report ? m.fromRegions(report.regions) : []));
  const [selected, setSelected] = useState<{ id: string; index: number } | null>(null);
  const [hover, setHover] = useState<string | null>(null);
  const [outline, setOutline] = useState(false);
  const [zoom, setZoom] = useState<number | null>(null);
  const [fit, setFit] = useState(1);
  const [drag, setDrag] = useState<Drag | null>(null);
  const [phase, setPhase] = useState<Phase>({ at: "edit" });
  const stage = useRef<HTMLDivElement>(null);
  const svg = useRef<SVGSVGElement>(null);
  const items = history.now;
  const scale = zoom ?? fit;
  const locked = session.state === "scanning" || phase.at === "busy";

  useEffect(() => {
    onDone(phase.at === "done");
    return () => onDone(false);
  }, [phase.at, onDone]);

  // The picture comes straight from memory and is released with the editor.
  useEffect(() => {
    let live: string | null = null;
    let gone = false;
    api.frame(id).then(
      (bytes) => {
        if (gone) return;
        live = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
        setUrl(live);
      },
      () => {},
    );
    return () => {
      gone = true;
      if (live) URL.revokeObjectURL(live);
    };
  }, [id]);

  // Suggestions arrive after scanning, and again when the rules change.
  const signature = report ? JSON.stringify(report.regions) : "";
  const seen = useRef(signature);
  useEffect(() => {
    if (seen.current === signature || !report) return;
    const first = seen.current === "";
    seen.current = signature;
    setHistory((h) => {
      const next = m.withSuggestions(h.now, report.regions);
      return first ? m.start(next) : m.commit(h, next);
    });
  }, [signature, report]);

  useLayoutEffect(() => {
    const el = stage.current;
    if (!el) return;
    const measure = () => setFit(Math.min((el.clientWidth - 40) / width, (el.clientHeight - 92) / height, 1));
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, [width, height]);

  const change = useCallback((next: m.Item[]) => {
    setHistory((h) => m.commit(h, next));
    setPhase({ at: "edit" });
  }, []);
  const zoomBy = useCallback((f: number) => setZoom((z) => Math.min(6, Math.max(0.1, (z ?? fit) * f))), [fit]);

  useEffect(() => {
    const el = stage.current;
    const wheel = (e: WheelEvent) => {
      if (!e.ctrlKey && !e.metaKey) return; // plain scrolling pans
      e.preventDefault();
      zoomBy(Math.exp(-e.deltaY / 240));
    };
    el?.addEventListener("wheel", wheel, { passive: false });
    return () => el?.removeEventListener("wheel", wheel);
  }, [zoomBy]);

  const finish = useCallback(async (target: "clipboard" | "file", confirmed = false, list = items) => {
    onError(null);
    setSelected(null);
    setPhase({ at: "busy" });
    try {
      const r = await api.export({ id, masks: m.masks(list), kept: m.kept(list), target, confirmed });
      if (r.result === "done") setPhase({ at: "done", target, verified: r.verified });
      else if (r.result === "leftovers") setPhase({ at: "leftovers", regions: r.regions, target });
      else if (r.result === "unverified") setPhase({ at: "unverified", target });
      else setPhase({ at: "edit" });
    } catch (e) {
      setPhase({ at: "edit" });
      onError(String(e));
    }
  }, [id, items, onError]);

  const coverLeftovers = (regions: Region[], target: "clipboard" | "file") => {
    let next = items;
    for (const box of regions.flatMap((r) => r.rects)) next = m.draw(next, m.clamp(box, width, height))[0];
    setHistory((h) => m.commit(h, next));
    void finish(target, false, next);
  };

  const canExport = !locked && (session.state !== "failed" || items.some((i) => i.on));

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (locked || (e.target as HTMLElement).closest("input, textarea, select")) return;
      const cmd = e.metaKey || e.ctrlKey;
      const sel = selected && items.find((i) => i.id === selected.id);
      if (cmd && e.key.toLowerCase() === "z") setHistory(e.shiftKey ? m.redo : m.undo);
      else if (cmd && e.key === "c" && canExport) void finish("clipboard");
      else if (cmd && e.key === "s" && canExport) void finish("file");
      else if (cmd && (e.key === "=" || e.key === "+")) zoomBy(1.25);
      else if (cmd && e.key === "-") zoomBy(0.8);
      else if (cmd && e.key === "0") setZoom(null);
      else if (e.key === "Escape") setSelected(null);
      else if (sel && (e.key === "Delete" || e.key === "Backspace")) change(m.remove(items, sel.id));
      else if (sel && e.key.startsWith("Arrow")) {
        const step = e.shiftKey ? 10 : 1;
        const [dx, dy] = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] }[e.key] ?? [0, 0];
        const b = sel.boxes[selected.index]!;
        change(m.setBox(items, sel.id, selected.index, m.clamp({ ...b, x: b.x + dx!, y: b.y + dy! }, width, height)));
      } else return;
      e.preventDefault();
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, [items, selected, change, finish, zoomBy, width, height, locked, canExport]);

  // ---- pointer ----
  const at = (e: RPointer) => {
    const r = svg.current!.getBoundingClientRect();
    return { x: ((e.clientX - r.left) / r.width) * width, y: ((e.clientY - r.top) / r.height) * height };
  };
  const down = (e: RPointer, target?: { id: string; index: number; box: Rect; corner?: m.Corner }) => {
    if (e.button !== 0 || locked) return;
    e.stopPropagation();
    svg.current!.setPointerCapture(e.pointerId);
    const from = at(e);
    if (!target) {
      setSelected(null);
      setDrag({ kind: "draw", from, box: { ...from, w: 0, h: 0 } });
    } else {
      setSelected({ id: target.id, index: target.index });
      setDrag({ kind: target.corner ? "resize" : "move", id: target.id, index: target.index, from, start: target.box, box: target.box, corner: target.corner });
    }
  };
  const move = (e: RPointer) => {
    if (!drag) return;
    const p = at(e);
    if (drag.kind === "draw") return setDrag({ ...drag, box: m.between(drag.from, p) });
    const [dx, dy] = [Math.round(p.x - drag.from.x), Math.round(p.y - drag.from.y)];
    setDrag({ ...drag, box: drag.kind === "resize" ? m.resize(drag.start, drag.corner!, dx, dy) : { ...drag.start, x: drag.start.x + dx, y: drag.start.y + dy } });
  };
  const up = () => {
    if (!drag) return;
    setDrag(null);
    const box = m.clamp(drag.box, width, height);
    if (drag.kind === "draw") {
      if (box.w * scale < 5 || box.h * scale < 5) return;
      const [next, made] = m.draw(items, box);
      change(next);
      setSelected({ id: made, index: 0 });
    } else if (JSON.stringify(box) !== JSON.stringify(drag.start) && box.w > 1 && box.h > 1) {
      change(m.setBox(items, drag.id, drag.index, box));
    }
  };

  const groups = useMemo(
    () => [...CATEGORIES, null].map((c) => ({ c, list: items.filter((i) => i.category === c) })).filter((g) => g.list.length),
    [items],
  );
  const sel = selected && items.find((i) => i.id === selected.id);
  const n = items.filter((i) => i.category !== null).length;
  const [r, g, b] = settings.mask.color;
  const ink = r * 299 + g * 587 + b * 114 > 128000 ? "#111820" : "#f0fdfa";
  const px = 1 / scale; // one screen pixel in image units

  return (
    <main className="editor">
      <div className="stage" ref={stage}>
        <div className={`sheet ${session.state}`} style={{ width: width * scale, height: height * scale }}>
          {url && <img src={url} alt="" draggable={false} />}
          <svg
            ref={svg} viewBox={`0 0 ${width} ${height}`} onPointerDown={(e) => down(e)} onPointerMove={move} onPointerUp={up} onPointerCancel={() => setDrag(null)}
            className={locked ? "locked" : ""}
          >
            {items.map((item, order) => (
              <g key={item.id} className={`item ${item.on ? "on" : "off"} ${outline ? "outline" : ""} ${hover === item.id || sel?.id === item.id ? "hot" : ""}`}>
                {item.boxes.map((stored, index) => {
                  const active = drag && drag.kind !== "draw" && drag.id === item.id && drag.index === index;
                  const box = active ? drag.box : stored;
                  const label = item.category && settings.mask.labels && item.on && !outline ? LABEL[item.category] : null;
                  const size = label ? Math.min(box.h * 0.46, (box.w * 0.8) / (label.length * 0.66)) : 0;
                  return (
                    <g key={index} style={{ animationDelay: `${Math.min(order * 70, 900)}ms` }} className="wipe">
                      <rect
                        x={box.x} y={box.y} width={Math.max(0, box.w)} height={Math.max(0, box.h)} fill={`rgb(${r},${g},${b})`} strokeWidth={2 * px}
                        role="checkbox" tabIndex={locked ? -1 : 0} aria-checked={item.on}
                        aria-label={t("editor.region", { name: t(catKey(item.category)), state: t(item.on ? "editor.on" : "editor.off") })}
                        onFocus={() => setSelected({ id: item.id, index })}
                        onPointerDown={(e) => down(e, { id: item.id, index, box: stored })}
                        onDoubleClick={() => change(m.toggle(items, item.id))}
                        onKeyDown={(e) => {
                          if (e.key !== " " && e.key !== "Enter") return;
                          e.preventDefault();
                          change(m.toggle(items, item.id));
                        }}
                      />
                      {label && size * scale > 4 && (
                        <text x={box.x + box.w / 2} y={box.y + box.h / 2} fontSize={size} fill={ink} textAnchor="middle" dominantBaseline="central">{label}</text>
                      )}
                    </g>
                  );
                })}
              </g>
            ))}
            {drag?.kind === "draw" && <rect className="drawing" x={drag.box.x} y={drag.box.y} width={drag.box.w} height={drag.box.h} strokeWidth={2 * px} />}
            {phase.at === "leftovers" && phase.regions.flatMap((x) => x.rects).map((x, i) => (
              <rect key={i} className="leftover" x={x.x} y={x.y} width={x.w} height={x.h} strokeWidth={3 * px} />
            ))}
            {sel?.boxes[selected!.index] && !drag && !locked && (["nw", "ne", "sw", "se"] as const).map((corner) => {
              const box = sel.boxes[selected!.index]!;
              return (
                <circle
                  key={corner} className={`handle ${corner}`} r={6 * px} strokeWidth={2 * px}
                  cx={corner.endsWith("w") ? box.x : box.x + box.w} cy={corner.startsWith("n") ? box.y : box.y + box.h}
                  onPointerDown={(e) => down(e, { id: sel.id, index: selected!.index, box, corner })}
                />
              );
            })}
          </svg>
          {session.state === "scanning" && <div className="beam" />}
          {sel && !drag && !locked && <Floating item={sel} box={sel.boxes[selected!.index]!} scale={scale} toggle={() => change(m.toggle(items, sel.id))} remove={() => (change(m.remove(items, sel.id)), setSelected(null))} />}
        </div>
      </div>

      <div className="tools">
        <button className="icon" title={t("editor.undo")} aria-label={t("editor.undo")} disabled={locked || !history.past.length} onClick={() => setHistory(m.undo)}><Icon name="undo" /></button>
        <button className="icon" title={t("editor.redo")} aria-label={t("editor.redo")} disabled={locked || !history.future.length} onClick={() => setHistory(m.redo)}><Icon name="redo" /></button>
        <hr />
        <button className="icon" title={t("editor.zoomout")} aria-label={t("editor.zoomout")} onClick={() => zoomBy(0.8)}><Icon name="minus" /></button>
        <button className="ghost zoom" title={t("editor.fit")} onClick={() => setZoom(null)}>{Math.round(scale * 100)}%</button>
        <button className="icon" title={t("editor.zoomin")} aria-label={t("editor.zoomin")} onClick={() => zoomBy(1.25)}><Icon name="plus" /></button>
        <hr />
        <div className="segmented" role="group">
          <button aria-pressed={!outline} onClick={() => setOutline(false)}>{t("editor.covered")}</button>
          <button aria-pressed={outline} id="view-outline" onClick={() => setOutline(true)}>{t("editor.outline")}</button>
        </div>
      </div>

      <aside>
        {session.state === "scanning" ? (
          <div className="intro"><div className="spinner" /><p>{t("editor.scanning")}</p></div>
        ) : phase.at === "done" ? (
          <div className="intro done">
            <span className="tick"><Icon name="check" size={26} /></span>
            <h2>{t(phase.target === "clipboard" ? "done.copied" : "done.saved")}</h2>
            <p className="hint">{t(phase.verified ? "done.verified" : "done.unverified")}</p>
            <button className="primary" onClick={() => void api.close(id)}>{t("done.next")}</button>
            <button className="ghost" onClick={() => setPhase({ at: "edit" })}>{t("done.keep")}</button>
          </div>
        ) : phase.at === "leftovers" ? (
          <div className="intro warn">
            <Icon name="alert" size={26} />
            <h2>{t(phase.regions.length === 1 ? "left.title_one" : "left.title", { n: phase.regions.length })}</h2>
            <p className="hint">{t("left.sub")}</p>
            <button className="primary" onClick={() => coverLeftovers(phase.regions, phase.target)}>{t("left.cover")}</button>
            <button onClick={() => void finish(phase.target, true)}>{t("left.anyway")}</button>
            <button className="ghost" onClick={() => setPhase({ at: "edit" })}>{t("left.back")}</button>
          </div>
        ) : phase.at === "unverified" ? (
          <div className="intro warn">
            <Icon name="alert" size={26} />
            <h2>{t("unver.title")}</h2><p className="hint">{t("unver.sub")}</p>
            <button onClick={() => void finish(phase.target, true)}>{t("left.anyway")}</button>
            <button className="ghost" onClick={() => setPhase({ at: "edit" })}>{t("left.back")}</button>
          </div>
        ) : (
          <>
            <div className="summary">
              <h2>{session.state === "failed" ? t("editor.failed") : n ? t(n === 1 ? "editor.count_one" : "editor.count", { n }) : t("editor.none")}</h2>
              <p className="hint">{t(session.state === "failed" ? "editor.failed.sub" : n ? "editor.review" : "editor.none.sub")}</p>
              {report?.warnings.map((w) => <p key={w} className="note"><Icon name="alert" size={16} /> {t(`warn.${w}`)}</p>)}
            </div>
            <div className="list">
              {groups.map(({ c, list }) => (
                <div className="cat" key={c ?? "drawn"}>
                  <div className="cat-head">
                    <span>{t(catKey(c))}</span><b>{list.length}</b>
                    <Switch label={t(catKey(c))} on={list.some((i) => i.on)} set={(on) => change(m.setCategory(items, c, on))} />
                  </div>
                  <div className="chips">
                    {list.map((i, k) => (
                      <button
                        key={i.id} className={i.on ? "" : "off"} aria-pressed={i.on} onMouseEnter={() => setHover(i.id)} onMouseLeave={() => setHover(null)}
                        onClick={() => change(m.toggle(items, i.id))}
                      >
                        <Icon name={i.on ? "cover" : "eye"} size={14} /> {k + 1}
                        {i.boxes.length > 1 && <small>{t("editor.lines", { n: i.boxes.length })}</small>}
                        {i.confidence === "low" && <small className="unsure">{t("editor.unsure")}</small>}
                      </button>
                    ))}
                  </div>
                </div>
              ))}
            </div>
            <footer>
              <button className="primary" id="copy-redacted" disabled={!canExport} onClick={() => void finish("clipboard")}><Icon name="copy" /> {t(phase.at === "busy" ? "editor.checking" : "editor.copy")}</button>
              <div className="pair">
                <button disabled={!canExport} onClick={() => void finish("file")}><Icon name="save" /> {t("editor.save")}</button>
                <button className="ghost" onClick={() => void api.close(id)}>{t("editor.discard")}</button>
              </div>
            </footer>
          </>
        )}
        {session.state === "scanning" && <footer><button onClick={() => void api.close(id)}>{t("editor.cancel")}</button></footer>}
      </aside>
    </main>
  );
}

function Floating({ item, box, scale, toggle, remove }: { item: m.Item; box: Rect; scale: number; toggle: () => void; remove: () => void }) {
  const t = useT();
  const above = box.y * scale > 46;
  return (
    <div className="floating" style={{ left: (box.x + box.w / 2) * scale, top: above ? box.y * scale - 42 : (box.y + box.h) * scale + 10 }}>
      {item.category ? (
        <button onClick={toggle}><Icon name={item.on ? "eye" : "cover"} size={15} /> {t(item.on ? "editor.show" : "editor.cover")}</button>
      ) : (
        <button onClick={remove}><Icon name="trash" size={15} /> {t("editor.delete")}</button>
      )}
    </div>
  );
}
