import { useState } from "react";
import { api, type Category, type Settings, type Snapshot } from "./api";
import { WatchCards } from "./Home";
import { useT } from "./i18n";
import { Icon, Logo } from "./icons";
import { Keys } from "./ui";

export const PRESETS: Record<"everything" | "developer" | "personal" | "support", Category[]> = {
  everything: ["api_key", "password", "random_string", "email", "phone", "card", "iban", "ip_address", "hostname", "user_path", "custom"],
  developer: ["api_key", "password", "random_string", "email", "ip_address", "hostname", "user_path", "custom"],
  personal: ["password", "email", "phone", "card", "iban", "custom"],
  support: ["api_key", "password", "email", "phone", "card", "ip_address", "hostname", "custom"],
};
export type Preset = keyof typeof PRESETS;

export function presetOf(categories: Category[]): Preset | "custom" {
  const want = [...categories].sort().join();
  return (Object.keys(PRESETS) as Preset[]).find((p) => [...PRESETS[p]].sort().join() === want) ?? "custom";
}

export function PresetPicker({ settings, update }: { settings: Settings; update: (p: Partial<Settings>) => void }) {
  const t = useT();
  const active = presetOf(settings.profile.categories);
  return (
    <div className="presets" role="radiogroup" aria-label={t("set.preset")}>
      {(Object.keys(PRESETS) as Preset[]).map((p) => (
        <button key={p} role="radio" aria-checked={p === active} onClick={() => update({ profile: { ...settings.profile, name: p, categories: PRESETS[p] } })}>
          <b>{t(`preset.${p}`)}</b>
          <span className="hint">{t(`preset.${p}.sub`)}</span>
        </button>
      ))}
    </div>
  );
}

export function Wizard({ snap, update, run }: { snap: Snapshot; update: (p: Partial<Settings>) => void; run: (p: Promise<unknown>) => void }) {
  const t = useT();
  const [step, setStep] = useState(0);
  const { settings, features } = snap;
  return (
    <main className="wizard">
      <div className="grip" data-tauri-drag-region />
      <div className="brand"><Logo size={30} /> SnipCensor</div>
      {step === 0 && (
        <section>
          <h1>{t("wiz.1")}</h1>
          <ul>
            <li><Icon name="check" /> {t("wiz.1.a")}</li>
            <li><Icon name="cover" /> {t("wiz.1.b")}</li>
            <li><Icon name="eye" /> {t("wiz.1.c")}</li>
          </ul>
        </section>
      )}
      {step === 1 && (
        <section><h1>{t("wiz.2")}</h1><p>{t("wiz.2.sub")}</p><PresetPicker settings={settings} update={update} /></section>
      )}
      {step === 2 && (
        <section>
          <h1>{t("wiz.3")}</h1>
          {features.private_capture ? <p>{t("wiz.3.capture")} <Keys combo={settings.shortcut} /></p> : <p>{t("set.capture.na")}</p>}
          <p className="hint">{t("wiz.3.watch")}</p>
          <WatchCards {...{ snap, update, run }} />
        </section>
      )}
      <footer>
        {step > 0 && <button className="ghost" onClick={() => setStep(step - 1)}>{t("wiz.back")}</button>}
        <span className="dots">{[0, 1, 2].map((i) => <i key={i} data-on={i === step} />)}</span>
        <button className="primary" id="wizard-next" onClick={() => (step < 2 ? setStep(step + 1) : (update({ onboarded: true }), run(api.state())))}>
          {t(step < 2 ? "wiz.next" : "wiz.finish")}
        </button>
      </footer>
    </main>
  );
}
