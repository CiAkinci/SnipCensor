import { useState } from "react";
import { api, CATEGORIES, type Settings as Prefs, type Snapshot } from "./api";
import { useT } from "./i18n";
import { Icon } from "./icons";
import { Keys, Row, Switch } from "./ui";
import { PresetPicker } from "./Wizard";

const COLORS: [string, [number, number, number]][] = [
  ["Teal", [15, 118, 110]], ["Black", [0, 0, 0]], ["Charcoal", [51, 65, 85]], ["White", [255, 255, 255]],
];

type Props = { snap: Snapshot; update: (p: Partial<Prefs>) => void; run: (p: Promise<unknown>) => void };

export function Settings({ snap, update, run }: Props) {
  const t = useT();
  const { settings: s, features, problems } = snap;
  const p = s.profile;
  const [note, setNote] = useState("");
  const setProfile = (patch: Partial<typeof p>) => update({ profile: { ...p, ...patch } });
  const say = (job: Promise<boolean>, message: string) => run(job.then((ok) => ok && setNote(message)));

  return (
    <main className="settings">
      <section>
        <h2>{t("set.hide")}</h2>
        <PresetPicker settings={s} update={update} />
        <div className="group">
          {CATEGORIES.map((c) => (
            <Row key={c} title={t(`cat.${c}`)} hint={t(`hint.${c}`)}>
              <Switch label={t(`cat.${c}`)} on={p.categories.includes(c)} set={(on) => setProfile({ categories: on ? [...p.categories, c] : p.categories.filter((x) => x !== c) })} />
            </Row>
          ))}
        </div>
        <Lines label={t("set.terms")} hint={t("set.terms.hint")} value={p.custom_terms ?? []} save={(custom_terms) => setProfile({ custom_terms })} />
        <Lines
          label={t("set.patterns")} hint={t("set.patterns.hint")} mono
          value={p.custom_patterns.map((x) => `${x.name} = ${x.pattern}`)}
          save={(lines) => setProfile({
            custom_patterns: lines.map((l, i) => {
              const at = l.indexOf(" = ");
              return at > 0 ? { name: l.slice(0, at).trim(), pattern: l.slice(at + 3).trim() } : { name: `Pattern ${i + 1}`, pattern: l };
            }),
          })}
        />
        <Lines label={t("set.regions")} hint={t("set.regions.hint")} inline value={p.phone_regions} save={(r) => setProfile({ phone_regions: r.map((x) => x.toUpperCase()) })} />
      </section>

      <section>
        <h2>{t("set.capture")}</h2>
        <div className="group">
          {features.private_capture ? (
            <Row title={t("set.shortcut")} hint={problems.shortcut ? <span className="bad">{t("set.shortcut.bad")}</span> : t("set.capture.hint")}>
              <ShortcutInput value={s.shortcut} set={(shortcut) => update({ shortcut })} />
            </Row>
          ) : <Row title={t("set.capture.na")} />}
          {problems.permission && <Row title={<span className="bad">{t("set.permission")}</span>} />}
        </div>
      </section>

      <section>
        <h2>{t("set.watch")}</h2>
        <p className="hint">{t("set.watch.hint")}</p>
        <div className="group">
          <Row title={t("set.folders")} hint={problems.folder ? <span className="bad">{t("set.folder.bad")}</span> : t("watch.folder.off")}>
            <Switch label={t("set.folders")} on={s.watch_folders && s.folders.length > 0} set={(on) => (on && !s.folders.length ? run(api.addFolder()) : update({ watch_folders: on }))} />
          </Row>
          {s.folders.map((f) => (
            <Row key={f} title={<code>{f}</code>}><button className="ghost" onClick={() => run(api.removeFolder(f))}>{t("set.remove")}</button></Row>
          ))}
          <Row title={<button className="link" onClick={() => run(api.addFolder())}>{t("set.addfolder")}</button>} />
          <Row title={t("set.clip")} hint={t(features.clipboard_watch ? "set.clip.hint" : "watch.clipboard.na")}>
            <Switch label={t("set.clip")} disabled={!features.clipboard_watch} on={s.watch_clipboard} set={(on) => update({ watch_clipboard: on })} />
          </Row>
          <Row title={t("set.auto")} hint={t("set.auto.hint")}>
            <Switch label={t("set.auto")} disabled={!s.watch_clipboard} on={s.auto_copy} set={(on) => update({ auto_copy: on })} />
          </Row>
        </div>
      </section>

      <section>
        <h2>{t("set.look")}</h2>
        <div className="group">
          <Row title={t("set.color")}>
            {COLORS.map(([name, color]) => (
              <button key={name} className="swatch" aria-label={name} aria-pressed={color.join() === s.mask.color.join()} style={{ background: `rgb(${color})` }} onClick={() => update({ mask: { ...s.mask, color } })} />
            ))}
          </Row>
          <Row title={t("set.labels")}><Switch label={t("set.labels")} on={s.mask.labels} set={(labels) => update({ mask: { ...s.mask, labels } })} /></Row>
        </div>
      </section>

      <section>
        <h2>{t("set.general")}</h2>
        <div className="group">
          <Row title={t("set.language")}>
            <select aria-label={t("set.language")} value={s.locale} onChange={(e) => update({ locale: e.target.value })}>
              <option value="">{t("set.language.auto")}</option><option value="en">English</option><option value="tr">Türkçe</option>
            </select>
          </Row>
          <Row title={t("set.login")}><Switch label={t("set.login")} on={snap.autostart} set={(on) => run(api.autostart(on))} /></Row>
          <Row title={t("set.rules")} hint={note}>
            <button onClick={() => say(api.importProfile(), t("set.imported"))}>{t("set.import")}</button>
            <button onClick={() => say(api.exportProfile(), t("set.exported"))}>{t("set.export")}</button>
          </Row>
        </div>
      </section>
    </main>
  );
}

function Lines({ label, hint, value, save, mono, inline }: { label: string; hint: string; value: string[]; save: (v: string[]) => void; mono?: boolean; inline?: boolean }) {
  const sep = inline ? ", " : "\n";
  const [text, setText] = useState(value.join(sep));
  const commit = () => save(text.split(inline ? /[\s,]+/ : "\n").map((x) => x.trim()).filter(Boolean));
  const common = { value: text, spellCheck: false, onBlur: commit, className: mono ? "mono" : "" };
  return (
    <label className="field">
      <span>{label}</span>
      {inline ? <input {...common} onChange={(e) => setText(e.target.value)} /> : <textarea rows={3} {...common} onChange={(e) => setText(e.target.value)} />}
      <span className="hint">{hint}</span>
    </label>
  );
}

function ShortcutInput({ value, set }: { value: string; set: (v: string) => void }) {
  const t = useT();
  const [listening, setListening] = useState(false);
  return (
    <>
      <button
        className={listening ? "listening" : ""}
        onClick={() => setListening(true)}
        onBlur={() => setListening(false)}
        onKeyDown={(e) => {
          if (!listening) return;
          e.preventDefault();
          if (e.key === "Escape") return setListening(false);
          const key = /^Key[A-Z]$/.test(e.code) ? e.code.slice(3) : /^Digit\d$/.test(e.code) ? e.code.slice(5) : /^F\d+$/.test(e.code) ? e.code : null;
          const mac = navigator.userAgent.includes("Mac");
          const mods = [(mac ? e.metaKey : e.ctrlKey) && "CmdOrCtrl", mac && e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift"].filter(Boolean);
          if (!key || (!mods.length && !key.startsWith("F"))) return;
          set([...mods, key].join("+"));
          setListening(false);
        }}
      >
        {listening ? t("set.shortcut.press") : value ? <Keys combo={value} /> : "-"}
      </button>
      {value && <button className="icon" aria-label={t("set.shortcut.clear")} onClick={() => set("")}><Icon name="close" size={14} /></button>}
    </>
  );
}
