// Compose docs/media/before-after.png and docs/media/social-preview.png from
// real output. Build the CLI first: cargo build --release -p snipcensor-cli
//   node scripts/media/compose.mjs
import { execFile } from "node:child_process";
import { access, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { promisify } from "node:util";

const run = promisify(execFile);
const root = path.resolve(import.meta.dirname, "../..");
const chrome = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const media = path.join(root, "docs/media");
const dir = await mkdtemp(path.join(tmpdir(), "snipcensor-media-"));
const data = async (file) => `data:image/png;base64,${(await readFile(file)).toString("base64")}`;
const css = "*{box-sizing:border-box;margin:0}body{font-family:-apple-system,'Segoe UI',Inter,sans-serif;color:#e6edf3;-webkit-font-smoothing:antialiased}";

async function shoot(name, [w, h], html) {
  const file = path.join(dir, `${name}.html`);
  await writeFile(file, `<!doctype html><meta charset=utf-8><style>${css}</style>${html}`);
  const png = path.join(media, `${name}.png`);
  await rm(png, { force: true });
  await run(chrome, ["--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run", `--user-data-dir=${dir}/${name}`,
    "--force-device-scale-factor=2", `--window-size=${w},${h}`, "--default-background-color=00000000", `--screenshot=${png}`, `file://${file}`], { timeout: 60_000 }).catch(() => {}); // Chrome sometimes crashes while closing
  await access(png);
}

try {
  const src = path.join(root, "fixtures/synthetic/terminal-env.png");
  const clean = path.join(dir, "clean.png");
  await run(path.join(root, "target/release/snipcensor"), ["redact", src, "-o", clean, "-p", "developer", "--no-review"]);
  const [before, after, review] = await Promise.all([data(src), data(clean), data(path.join(media, "review-dark.png"))]);
  const logo = (await readFile(path.join(root, "assets/logo.svg"), "utf8")).replace("<svg ", '<svg width="72" height="72" ');

  const shot = (img, tag, ink) => `<figure style="flex:1;border-radius:12px;overflow:hidden;border:1px solid #28323d;background:#0d1117;position:relative;height:348px">
    <div style="position:absolute;inset:0;background:url(${img}) 0 -38px/1180px auto no-repeat"></div>
    <figcaption style="position:absolute;right:14px;top:14px;font:600 14px/1 inherit;font-family:inherit;padding:7px 12px;border-radius:99px;${ink}">${tag}</figcaption></figure>`;
  await Promise.all([
    shoot("before-after", [1240, 348], `<div style="display:flex;gap:16px">${shot(before, "Before", "background:#3b1d1f;color:#fda4a4")}${shot(after, "After", "background:#0f3b37;color:#5eead4")}</div>`),
    shoot("social-preview", [1280, 640], `<div style="width:1280px;height:640px;background:#0f1418;position:relative;overflow:hidden">
      <div style="position:absolute;left:72px;top:150px;width:510px">${logo}
        <h1 style="font-size:56px;line-height:1.06;letter-spacing:-.025em;margin:26px 0 20px">Take screenshots.<br>Not risks.</h1>
        <p style="font-size:23px;line-height:1.45;color:#9fb0bf">Finds secrets and personal data in screenshots and covers them before you share. Fully offline.</p>
        <p style="margin-top:26px;font-size:20px;font-weight:600;color:#5eead4">SnipCensor</p></div>
      <img src="${review}" style="position:absolute;left:624px;top:84px;width:860px;border-radius:14px;box-shadow:0 0 0 1px #2a3540,0 30px 80px #000a"></div>`),
  ]);
} finally {
  await rm(dir, { recursive: true, force: true });
}
