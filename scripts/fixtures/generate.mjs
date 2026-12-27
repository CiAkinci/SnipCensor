// Regenerate fixtures/synthetic and fixtures/holdout. Needs Chrome or Chromium: set CHROME to its path.
//   node scripts/fixtures/generate.mjs
import { execFile } from "node:child_process";
import { mkdtemp, writeFile, rm, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";
import { promisify } from "node:util";
import { holdout } from "./holdout.mjs";
import { page, scenes } from "./scenes.mjs";

const run = promisify(execFile);
const chrome = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const root = path.resolve(import.meta.dirname, "../../fixtures");
for (const s of scenes) s.dir = path.join(root, "synthetic");
for (const s of holdout) s.dir = path.join(root, "holdout");
for (const d of ["synthetic", "holdout"]) await mkdir(path.join(root, d), { recursive: true });

async function render(scene) {
  const dir = await mkdtemp(path.join(tmpdir(), "snipcensor-fixture-"));
  try {
    const html = path.join(dir, "index.html");
    await writeFile(html, page(scene));
    const [w, h] = scene.size;
    const args = (extra, url) => [
      "--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run",
      `--user-data-dir=${dir}/profile`, `--force-device-scale-factor=${scene.scale}`,
      `--window-size=${w},${h}`, ...extra, url,
    ];
    const png = path.join(scene.dir, `${scene.name}.png`);
    await run(chrome, args([`--screenshot=${png}`], `file://${html}`), { timeout: 60_000 });
    const { stdout } = await run(chrome, args(["--dump-dom"], `file://${html}#truth`), { timeout: 60_000 });
    const truth = JSON.parse(stdout.split("TRUTH")[1]);
    await writeFile(
      path.join(scene.dir, `${scene.name}.json`),
      JSON.stringify({ negative: !!scene.negative, items: truth }, null, 1) + "\n",
    );
    console.log(`${scene.name}: ${truth.length} labelled items`);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
}

// Optional scene names limit what is rendered.
const only = process.argv.slice(2);
const queue = [...scenes, ...holdout].filter((s) => !only.length || only.includes(s.name));
await Promise.all(Array.from({ length: 3 }, async () => {
  for (let s; (s = queue.shift()); ) await render(s);
}));
