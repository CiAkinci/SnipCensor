import { api, type Settings, type Snapshot } from "./api";
import { useT } from "./i18n";
import { Icon } from "./icons";
import { Keys, Switch } from "./ui";

type Props = { snap: Snapshot; update: (p: Partial<Settings>) => void; run: (p: Promise<unknown>) => void; open: (id: number) => void };

export function Home({ snap, update, run, open }: Props) {
  const t = useT();
  const { settings, features, paused } = snap;
  return (
    <main className="home">
      <section className="frame">
        <i /><i /><i /><i />
        <h1>{t("home.title")}</h1>
        <p>{t("home.sub")}</p>
        <div className="actions">
          {features.private_capture && (
            <button className="primary" onClick={() => run(api.capture())}>
              <Icon name="capture" /> {t("home.capture")} <Keys combo={settings.shortcut} />
            </button>
          )}
          <button onClick={() => run(api.choose())}><Icon name="open" /> {t("home.open")}</button>
          <button onClick={() => run(api.paste())}><Icon name="paste" /> {t("home.paste")}</button>
        </div>
        <button className="link" id="try-sample" onClick={() => run(api.sample())}>{t("home.sample")}</button>
      </section>
      {snap.problems.permission && <p className="note bad"><Icon name="alert" /> {t("set.permission")}</p>}
      {snap.sessions.length > 0 && (
        <section className="waiting">
          <h2>{t("home.waiting")}</h2>
          {snap.sessions.map((s) => (
            <button key={s.id} onClick={() => open(s.id)}>
              <span>{t(`source.${s.source}`)}</span>
              <span className="hint">{s.state === "scanning" ? t("status.scanning") : s.state === "failed" ? t("editor.failed") : t(s.report.regions.length === 1 ? "editor.count_one" : "editor.count", { n: s.report.regions.length })}</span>
            </button>
          ))}
        </section>
      )}
      <WatchCards {...{ snap, update, run }} />
      {paused && <p className="hint center">{t("watch.paused")}</p>}
    </main>
  );
}

export function WatchCards({ snap, update, run }: Omit<Props, "open">) {
  const t = useT();
  const { settings, features } = snap;
  const folderOn = settings.watch_folders && settings.folders.length > 0;
  return (
    <section className="cards">
      <div className="card">
        <Icon name="folder" size={20} />
        <div><b>{t("watch.folder")}</b><span className="hint">{t(folderOn ? "watch.on" : "watch.folder.off")}</span></div>
        <Switch label={t("watch.folder")} on={folderOn} set={(on) => (on && !settings.folders.length ? run(api.addFolder()) : update({ watch_folders: on }))} />
      </div>
      <div className="card">
        <Icon name="clipboard" size={20} />
        <div>
          <b>{t("watch.clipboard")}</b>
          <span className="hint">{t(!features.clipboard_watch ? "watch.clipboard.na" : settings.watch_clipboard ? "watch.on" : "watch.clipboard.off")}</span>
        </div>
        <Switch label={t("watch.clipboard")} disabled={!features.clipboard_watch} on={settings.watch_clipboard} set={(on) => update({ watch_clipboard: on })} />
      </div>
    </section>
  );
}
