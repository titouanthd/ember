#!/usr/bin/env node
// Captures the itch.io screenshots of Scaling Law from the real web build.
//
// An incremental game takes an hour to reach its late eras, so nothing is
// played live here. `examples/stage_saves.rs` lets the game's own careful
// bot play a run headless and writes real saves at five points (early,
// mid, a story card, late, the final choice). This script serves
// dist/web/, opens headless Chrome over the DevTools protocol, puts each
// save into localStorage["scaling-law:run"], reloads, presses Enter
// (CONTINUE) and takes the screenshot. The last save answers the final
// choice to reach an ending.
//
// Requires: Node 22+ (global fetch/WebSocket), Google Chrome, cargo, and a
// fresh bundle from ./tools/build-web.sh.
// Output:   dist/itch-media/screenshots/*.png (1920×1200: the 1280×800
//           design space at 1.5×)
//
// Usage:    node tools/itch-media/capture-screenshots.mjs

import { spawn, execFileSync } from "node:child_process";
import { createServer } from "node:http";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, extname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const CRATE = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const WEB = join(CRATE, "dist/web");
const SAVES = join(CRATE, "dist/itch-media/saves");
const OUT = join(CRATE, "dist/itch-media/screenshots");
const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const W = 1280, H = 800, SCALE = 1.5;
const HTTP_PORT = 8766, CDP_PORT = 9335;
// miniquad key codes
const ENTER = 257, SPACE = 32;

if (!existsSync(join(WEB, "index.html"))) {
  console.error(`No web bundle in ${WEB}. Run ./tools/build-web.sh first.`);
  process.exit(1);
}
mkdirSync(OUT, { recursive: true });

console.log("→ Staging saves with the headless bot…");
execFileSync("cargo", ["run", "-q", "--release", "-p", "scaling-law", "--example", "stage_saves", "--", SAVES],
  { stdio: "inherit", cwd: CRATE });
const save = (name) => readFileSync(join(SAVES, `${name}.ron`), "utf8");

// ─── Static server for dist/web ───
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };
const server = createServer((req, res) => {
  const path = join(WEB, decodeURIComponent(req.url.split("?")[0]).replace(/\/$/, "/index.html"));
  if (!path.startsWith(WEB) || !existsSync(path)) { res.writeHead(404).end(); return; }
  res.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream" });
  res.end(readFileSync(path));
}).listen(HTTP_PORT, "127.0.0.1");

// ─── Chrome + CDP ───
const chrome = spawn(CHROME, ["--headless=new", `--remote-debugging-port=${CDP_PORT}`,
  `--user-data-dir=${mkdtempSync(join(tmpdir(), "scaling-law-shots-"))}`, `--window-size=${W},${H}`,
  "--hide-scrollbars", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "about:blank"],
  { stdio: "ignore" });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let targets;
for (let i = 0; i < 50 && !targets; i++) {
  try { targets = await (await fetch(`http://127.0.0.1:${CDP_PORT}/json`)).json(); } catch { await sleep(200); }
}
const ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let nextId = 0;
const pending = new Map();
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) { pending.get(m.id)(m.result); pending.delete(m.id); }
};
const send = (method, params = {}) => new Promise((r) => {
  const id = ++nextId; pending.set(id, r); ws.send(JSON.stringify({ id, method, params }));
});
const js = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true })).result?.value;
const shot = async (name) => {
  const { data } = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(OUT, `${name}.png`), Buffer.from(data, "base64"));
  console.log(`  ✓ ${name}.png`);
};
const key = async (code) => {
  await js(`wasm_exports.key_down(${code}, 0, false); wasm_exports.key_press(${code})`);
  await sleep(40);
  await js(`wasm_exports.key_up(${code}, 0)`);
};

// A left click at (x, y) in the 1280×800 design space (= CSS pixels here).
const click = async (x, y) => {
  for (const type of ["mouseMoved", "mousePressed", "mouseReleased"]) {
    await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
    await sleep(60);
  }
};

// Loads the page with `run` (a save, or null) and `meta` in localStorage.
const META_FRESH = "(endings: [], muted: false, runs: 0, best_time: None)";
const META_SEEN = '(endings: ["unplugged", "cage"], muted: false, runs: 2, best_time: None)';
async function open(run, meta) {
  await js(`localStorage.clear();
    localStorage.setItem("scaling-law:meta", ${JSON.stringify(meta)});
    ${run === null ? "" : `localStorage.setItem("scaling-law:run", ${JSON.stringify(run)});`}`);
  await send("Page.reload", { ignoreCache: true });
  await sleep(300);
  for (let i = 0; i < 100 && !(await js("typeof wasm_exports !== 'undefined' && typeof gl !== 'undefined'")); i++) {
    await sleep(100);
  }
  await sleep(1500);
}
// Continues a staged run and waits for the panels and tweens to settle.
async function play(name, meta = META_SEEN) {
  await open(save(name), meta);
  await key(ENTER);
  await sleep(3000);
}

try {
  await send("Page.enable");
  await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: SCALE, mobile: false });
  await send("Page.navigate", { url: `http://127.0.0.1:${HTTP_PORT}/` });
  await sleep(500);
  console.log(`→ Capturing into ${OUT}`);

  await open(null, META_SEEN);
  await shot("01-title");

  await play("early");
  await shot("02-garage");

  await play("mid");
  await shot("03-the-lab");

  await play("card");
  await shot("04-story-card");

  await play("late");
  await shot("05-singularity");

  await play("final");
  await shot("06-final-choice");

  // A card types its text out; Space finishes it (and does nothing once
  // it is done), so the click lands on a choice, not on the text.
  await key(SPACE);
  await sleep(600);
  await click(640, 490); // choice 1: "Give it the keys to the world"
  await sleep(9000);
  await shot("07-ending");
} finally {
  ws.close();
  chrome.kill();
  server.close();
}
