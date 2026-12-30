#!/usr/bin/env node
// Real-browser check for particle range ZIP resume after a page reload.
//
// Serves web/dist, exports a real particle range ZIP, saves the download to
// disk, reloads the page, checks the IndexedDB offer and manifest, clicks
// "Use saved ZIP", exports again and verifies all frames were reused. Also
// checks graceful behaviour when IndexedDB is unavailable.
//
// Run: OPENEMBER_WASM=... node web/scripts/build-web.mjs
//      node web/scripts/check-particle-zip-reload.mjs

import { chromium } from "playwright";
import { startServer } from "./serve-web.mjs";
import { readZip, fnv1a64Hex } from "../src/export-formats.js";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const TMP = fs.mkdtempSync(path.join(os.tmpdir(), "openember-zip-reload-"));
const results = [];
let failed = 0;
function ok(name, pass, detail = "") {
  const good = Boolean(pass);
  if (!good) failed++;
  results.push({ name, ok: good, detail: String(detail) });
  console.log(`${good ? "ok  " : "FAIL"} ${name}${detail ? "  [" + detail + "]" : ""}`);
}
const finite = (v) => typeof v === "number" && Number.isFinite(v);
function auditZip(buf, manifestName = "spark.manifest.json") {
  const entries = readZip(new Uint8Array(buf));
  const names = [...entries.keys()];
  const manifest = JSON.parse(new TextDecoder().decode(entries.get(manifestName)));
  const frames = manifest.files.map((f) => {
    const data = entries.get(f.path);
    return { path: f.path, bytes: data ? data.length : -1, recordedBytes: f.bytes, checksum: data ? fnv1a64Hex(data) : "", recordedChecksum: f.checksum };
  });
  return { names, manifest, frames };
}
function downloadBytes(download) {
  const dest = path.join(TMP, `${Date.now()}-${download.suggestedFilename()}`);
  return download.saveAs(dest).then(() => ({ dest, buf: fs.readFileSync(dest) }));
}
async function setParticleRange(page) {
  await page.selectOption("#export-particle-format", "json");
  await page.selectOption("#export-particle-stream", "full");
  await page.fill("#export-particle-start", "2");
  await page.fill("#export-particle-end", "6");
  await page.fill("#export-particle-step", "2");
  await page.fill("#export-particle-name", "spark");
  await page.selectOption("#export-particle-one-file", "1");
  await page.selectOption("#export-particle-spawn", "1");
  await page.selectOption("#export-particle-resume", "1");
}
async function waitReady(page) {
  await page.waitForFunction(() => window.__openember && window.__openember.status().ready, null, { timeout: 90000 });
  await page.waitForFunction(() => { const s = window.__openember.status(); return s.preset === "particle-sparks" && !s.loading; }, null, { timeout: 30000 });
  // Pause playback if it started.
  for (let i = 0; i < 3; i++) {
    const playing = await page.evaluate(() => {
      const s = window.__openember.status();
      if (s.playing) document.querySelector("#btn-play").click();
      return s.playing;
    });
    if (!playing) break;
    await page.waitForTimeout(60);
  }
}

const { server, port } = await startServer(0);
const base = `http://127.0.0.1:${port}/?res=16&preset=particle-sparks`;
const browser = await chromium.launch({ args: ["--no-sandbox", "--disable-dev-shm-usage", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] });
const report = { base, first: null, reload: null, second: null, forget: null, unavailable: null };
try {
  const errors = [];
  const context = await browser.newContext({ acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  const page = await context.newPage();
  page.setDefaultTimeout(90000);
  page.on("pageerror", (e) => errors.push("pageerror: " + e.message));
  page.on("console", (m) => { if (m.type() === "error") errors.push("console: " + m.text()); });
  await page.goto(base, { waitUntil: "load" });
  await waitReady(page);
  const before = await page.evaluate(() => window.__openember.savedParticleZip());
  ok("fresh page has no saved particle ZIP offer", before === null && await page.locator("#export-particle-zip-saved").isHidden(), JSON.stringify(before));

  await page.click("#btn-export");
  await setParticleRange(page);
  const [firstDown] = await Promise.all([
    page.waitForEvent("download", { timeout: 180000 }),
    page.click("#btn-export-particles-zip"),
  ]);
  const first = await downloadBytes(firstDown);
  const firstAudit = auditZip(first.buf);
  const firstFlash = await page.locator("#export-flash").textContent();
  const firstSaved = await page.evaluate(() => window.__openember.savedParticleZip());
  await page.waitForFunction(() => window.__openember.savedParticleZip() !== null, null, { timeout: 30000 });
  const firstOffer = await page.locator("#export-particle-zip-saved-text").textContent();
  report.first = {
    name: firstDown.suggestedFilename(), bytes: first.buf.length, sha256: null,
    manifestResumed: firstAudit.manifest.resumed, files: firstAudit.manifest.files.length,
    archiveNames: firstAudit.names, manifest: firstAudit.manifest,
    savedBytes: firstSaved?.byteLength, savedName: firstSaved?.zipName, savedAt: firstSaved?.savedAt,
    flash: firstFlash, offer: firstOffer, diskPath: first.dest,
  };
  ok("first particle range ZIP is a real file with manifest first and 3 frames",
    first.buf.length === 221981 && firstDown.suggestedFilename() === "spark-particles-f2-f6.zip" && firstAudit.names[0] === "spark.manifest.json" &&
    firstAudit.names.join(",") === "spark.manifest.json,spark.2.json,spark.4.json,spark.6.json" && firstAudit.manifest.resumed === 0 &&
    firstAudit.manifest.files.length === 3 && firstAudit.frames.every((f) => f.bytes === f.recordedBytes && f.checksum === f.recordedChecksum),
    `${first.buf.length} bytes, ${firstAudit.names.join(", ")}`);
  ok("first export stores the same ZIP bytes in IndexedDB and shows the saved-ZIP offer",
    firstSaved && firstSaved.byteLength === first.buf.length && firstSaved.zipName === "spark-particles-f2-f6.zip" &&
    firstSaved.manifest.resumed === 0 && firstSaved.frameCount === 3 && /Saved ZIP: spark-particles-f2-f6\.zip/.test(firstOffer || "") && /frames \[2, 4, 6\], step 2, file_count 3, resumed 0/.test(firstOffer || ""),
    `${firstSaved?.byteLength} bytes, offer "${String(firstOffer).slice(0, 180)}"`);

  // Reload the page: the in-memory cache is gone; only IndexedDB survives.
  await page.reload({ waitUntil: "load" });
  await waitReady(page);
  const afterReload = await page.evaluate(() => window.__openember.savedParticleZip());
  await page.click("#btn-export");
  await setParticleRange(page);
  await page.waitForFunction(() => { const el = document.querySelector("#export-particle-zip-saved"); return el && !el.hidden; }, null, { timeout: 15000 });
  const offerVisible = await page.locator("#export-particle-zip-saved").isVisible();
  const offerText = await page.locator("#export-particle-zip-saved-text").textContent();
  const useVisible = await page.locator("#btn-export-particles-zip-use").isVisible();
  report.reload = { saved: afterReload, offerVisible, useVisible, offerText };
  ok("after reload the saved ZIP is offered back with its manifest and a Use saved ZIP button",
    afterReload && afterReload.byteLength === first.buf.length && afterReload.zipName === "spark-particles-f2-f6.zip" &&
    afterReload.manifest.resumed === 0 && afterReload.frameCount === 3 && offerVisible && useVisible &&
    /frames \[2, 4, 6\], step 2, file_count 3, resumed 0/.test(offerText || ""),
    `${afterReload?.zipName}, ${afterReload?.byteLength} bytes, offer "${String(offerText).slice(0, 200)}"`);

  await page.click("#btn-export-particles-zip-use");
  const useFlash = await page.locator("#export-flash").textContent();
  const [secondDown] = await Promise.all([
    page.waitForEvent("download", { timeout: 180000 }),
    page.click("#btn-export-particles-zip"),
  ]);
  const second = await downloadBytes(secondDown);
  const secondAudit = auditZip(second.buf);
  const secondFlash = await page.locator("#export-flash").textContent();
  const secondSaved = await page.evaluate(() => window.__openember.savedParticleZip());
  report.second = {
    name: secondDown.suggestedFilename(), bytes: second.buf.length, manifestResumed: secondAudit.manifest.resumed,
    archiveNames: secondAudit.names, manifest: secondAudit.manifest, flash: secondFlash,
    useFlash, savedResumed: secondSaved?.resumed, savedBytes: secondSaved?.byteLength,
    framesMatchFirst: secondAudit.frames.every((f, i) => f.checksum === firstAudit.frames[i].checksum && f.bytes === firstAudit.frames[i].bytes),
  };
  ok("after reload Use saved ZIP reuses all 3 frames from the saved manifest (0 encoded)",
    second.buf.length === first.buf.length && secondAudit.manifest.resumed === 3 && secondAudit.manifest.files.length === 3 &&
    secondAudit.names[0] === "spark.manifest.json" && secondAudit.frames.every((f, i) => f.checksum === firstAudit.frames[i].checksum && f.bytes === firstAudit.frames[i].bytes) &&
    /resumed after 3 kept frame\(s\)/.test(secondFlash || "") && /Using saved ZIP spark-particles-f2-f6\.zip/.test(useFlash || "") &&
    secondSaved?.resumed === 3 && secondSaved?.byteLength === second.buf.length,
    `${second.buf.length} bytes, manifest resumed ${secondAudit.manifest.resumed}, encoded ${secondAudit.manifest.files.length - secondAudit.manifest.resumed}`);

  // Forget clears IndexedDB and hides the offer; exporting again writes fresh.
  await page.click("#btn-export-particles-zip-forget");
  await page.waitForFunction(() => window.__openember.savedParticleZip() === null, null, { timeout: 15000 });
  const forgetFlash = await page.locator("#export-flash").textContent();
  const thirdSaved = await page.evaluate(() => window.__openember.savedParticleZip());
  const offerHidden = await page.locator("#export-particle-zip-saved").isHidden();
  const [freshDown] = await Promise.all([
    page.waitForEvent("download", { timeout: 180000 }),
    page.click("#btn-export-particles-zip"),
  ]);
  const fresh = await downloadBytes(freshDown);
  const freshAudit = auditZip(fresh.buf);
  const freshSaved = await page.evaluate(() => window.__openember.savedParticleZip());
  report.forget = { flash: forgetFlash, saved: thirdSaved, offerHidden, freshBytes: fresh.buf.length, freshResumed: freshAudit.manifest.resumed, freshSavedResumed: freshSaved?.resumed };
  ok("Forget saved ZIP clears IndexedDB, removes the offer and the next export writes fresh frames",
    thirdSaved === null && offerHidden && /Forgot the saved particle ZIP/.test(forgetFlash || "") &&
    fresh.buf.length === first.buf.length && freshAudit.manifest.resumed === 0 && freshSaved?.resumed === 0 &&
    freshAudit.frames.every((f, i) => f.checksum === firstAudit.frames[i].checksum),
    `${forgetFlash}; next ZIP ${fresh.buf.length} bytes, manifest resumed ${freshAudit.manifest.resumed}`);

  ok("no page errors in the reload flow", errors.length === 0, errors.join(" | "));

  // IndexedDB unavailable: the export still downloads, and the UI says resume after reload is off.
  const badErrors = [];
  const badCtx = await browser.newContext({ acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  await badCtx.addInitScript(() => {
    try { Object.defineProperty(window, "indexedDB", { value: undefined, configurable: true }); } catch (err) { /* ignore */ }
  });
  const badPage = await badCtx.newPage();
  badPage.setDefaultTimeout(90000);
  badPage.on("pageerror", (e) => badErrors.push("pageerror: " + e.message));
  badPage.on("console", (m) => { if (m.type() === "error") badErrors.push("console: " + m.text()); });
  await badPage.goto(base, { waitUntil: "load" });
  await waitReady(badPage);
  await badPage.click("#btn-export");
  await setParticleRange(badPage);
  const [badDown] = await Promise.all([
    badPage.waitForEvent("download", { timeout: 180000 }),
    badPage.click("#btn-export-particles-zip"),
  ]);
  const bad = await downloadBytes(badDown);
  const badAudit = auditZip(bad.buf);
  const badFlash = await badPage.locator("#export-flash").textContent();
  const badOfferHidden = await badPage.locator("#export-particle-zip-saved").isHidden();
  const badStorageError = await badPage.evaluate(() => window.__openember.particleZipStorageError());
  report.unavailable = { bytes: bad.buf.length, resumed: badAudit.manifest.resumed, flash: badFlash, offerHidden: badOfferHidden, storageError: badStorageError, errors: badErrors };
  ok("without IndexedDB the ZIP still downloads and the flash says saved-ZIP resume after reload is off",
    bad.buf.length === 221981 && badAudit.manifest.resumed === 0 && badAudit.names[0] === "spark.manifest.json" &&
    /Saved-ZIP resume after reload is off/.test(badFlash || "") && /IndexedDB is not available/.test(badStorageError || "") &&
    badOfferHidden && badErrors.length === 0,
    `${bad.buf.length} bytes, "${String(badFlash).slice(-140)}"`);
  await badCtx.close();
  await context.close();
} finally {
  await browser.close();
  server.close();
}
console.log(`\nparticle ZIP reload check: ${results.length - failed}/${results.length} passed`);
console.log(`report: ${JSON.stringify({ ...report, tmp: TMP })}`);
if (failed) process.exit(1);
