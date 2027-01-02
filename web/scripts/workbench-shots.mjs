// Captures the web workbench (web/workbench.html) with Playwright Chromium at
// 1440x900 and 390x844, dark and light, comfortable and compact. Output:
// docs/measurements/workbench-web-<mode>-<density>-<W>x<H>.png
// Run from the repo root:  node web/scripts/workbench-shots.mjs
// Setup: npm ci in web/, npx playwright install --with-deps chromium
import { chromium } from "playwright";
import { spawn } from "node:child_process";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..", "..");
const web = resolve(here, "..");
const out = resolve(root, "docs", "measurements");
const port = 8137;
mkdirSync(out, { recursive: true });

const server = spawn("python3", ["-m", "http.server", String(port)], { cwd: web, stdio: "ignore" });
const stop = () => { try { server.kill(); } catch {} };
process.on("exit", stop);

const v070Cases = [
  ["mesh-viewport", "Imported mesh viewport (0.70.0)"],
  ["particle-spawn", "Particle spawn range controls (0.70.0)"],
  ["aov-pressure-six-point", "Pressure and Six Point AOV controls (0.70.0)"],
  ["volume-chain-note", "Volume processing viewport note (0.70.0)"],
  ["modulator-note", "Generic modulator evaluation note (0.71.0)"],
  ["age-channel-note", "Smoke age channel note (0.72.0)"],
  ["mesh-rotation", "Mesh rotation controls (0.72.0)"],
  ["volume-limit-notice", "Volume limit notice and WebGL 1 AOV fallback note (0.73.0)"],
];
const sizes = [[1440, 900], [390, 844]];
const modes = ["dark", "light"];
const densities = ["comfortable", "compact"];

let browser;
for (let attempt = 0; attempt < 30 && !browser; attempt++) {
  try {
    browser = await chromium.launch({ args: ["--no-sandbox", "--disable-gpu", "--use-gl=swiftshader"] });
  } catch (error) {
    if (attempt === 29) throw error;
    await new Promise((r) => setTimeout(r, 500));
  }
}
for (const [width, height] of sizes) {
  for (const mode of modes) {
    for (const density of densities) {
      const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1 });
      await context.addInitScript(([m, d]) => {
        localStorage.setItem("openember-wb-mode", m);
        localStorage.setItem("openember-wb-density", d);
      }, [mode, density]);
      const page = await context.newPage();
      page.on("pageerror", (e) => console.log(`pageerror (${mode} ${density} ${width}x${height}): ${e.message}`));
      page.on("console", (m) => { if (m.type() === "error") console.log(`console error: ${m.text()}`); });
      let ready = false;
      for (let attempt = 0; attempt < 30 && !ready; attempt++) {
        try {
          await page.goto(`http://127.0.0.1:${port}/workbench.html`, { waitUntil: "load", timeout: 15000 });
          ready = true;
        } catch (error) {
          if (attempt === 29) throw error;
          await new Promise((r) => setTimeout(r, 500));
        }
      }
      await page.waitForTimeout(400);
      const cards = await page.locator("#workbench > .oe-card").count();
      if (cards === 0) throw new Error(`workbench is empty at ${width}x${height} (${mode} ${density}): no .oe-card rendered`);
      const name = `workbench-web-${mode}-${density}-${width}x${height}.png`;
      await page.screenshot({ path: resolve(out, name), fullPage: false });
      console.log(`wrote docs/measurements/${name}`);
      // v0.70.0 cases sit far down the page, so capture each new card too:
      // the viewport-only screenshot does not reach them at 390 px.
      for (const [slug, title] of v070Cases) {
        const card = page.locator("#workbench > .oe-card").filter({ has: page.locator("h2", { hasText: title }) });
        if ((await card.count()) !== 1) throw new Error(`workbench card missing or duplicated: ${title}`);
        const cardName = `workbench-web-${mode}-${density}-${width}x${height}-${slug}.png`;
        await card.screenshot({ path: resolve(out, cardName) });
        console.log(`wrote docs/measurements/${cardName}`);
      }
      await context.close();
    }
  }
}
await browser.close();
stop();
