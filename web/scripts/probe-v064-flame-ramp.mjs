// v0.64.0 item 2 Chromium probe: wire a Colour Ramp into Render, edit saved
// ramp stops, and measure flame-region canvas pixels before and after.
// Usage: node web/scripts/probe-v064-flame-ramp.mjs <before|after> <output-dir> [port]
// Serve web/dist (built) at 127.0.0.1:<port> first. Set CHROMIUM_PATH if needed.
import { chromium } from "playwright";
import { writeFileSync } from "node:fs";
const phase = process.argv[2] || "before";
const outDir = process.argv[3] || "/tmp";
const port = process.argv[4] || "8189";
const exe = process.env.CHROMIUM_PATH || "/workspace/homes/a5fb96e090420965acb87aae/.cache/ms-playwright/chromium_headless_shell-1260/chrome-headless-shell-linux64/chrome-headless-shell";
const browser = await chromium.launch({ headless: true, executablePath: exe, args: ["--no-sandbox","--disable-dev-shm-usage","--enable-unsafe-swiftshader","--ignore-gpu-blocklist"] });
const results = [];
for (const mode of ["dark", "light"]) {
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  await ctx.addInitScript((m) => localStorage.setItem("openember-web-theme", m), mode);
  const page = await ctx.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => { if (m.type() === "error") errors.push(m.text()); });
  await page.goto(`http://127.0.0.1:${port}/?res=24`, { waitUntil: "load" });
  await page.waitForFunction(() => window.__openember && window.__openember.status().ready, null, { timeout: 90000 });
  await page.click("#btn-reset");
  await page.waitForTimeout(400);
  await page.evaluate(() => window.__openember.selectNode(1));
  await page.evaluate(() => window.__openember.stepFrames(30));
  const sample = async () => page.evaluate(async () => {
    const a = window.__openember;
    const p = await a.renderNow();
    const c = document.querySelector("#viewport");
    const off = document.createElement("canvas"); off.width = c.width; off.height = c.height;
    const g = off.getContext("2d"); g.drawImage(c, 0, 0);
    const W = off.width, H = off.height;
    const d = g.getImageData(0, 0, W, H).data;
    let sum = [0,0,0], warm = 0, cool = 0, bright = 0, n = 0;
    let warmSum = [0,0,0], coolSum = [0,0,0], warmN = 0, coolN = 0;
    // center flame region
    const x0 = Math.floor(W*0.15), x1 = Math.floor(W*0.85), y0 = Math.floor(H*0.15), y1 = Math.floor(H*0.95);
    for (let y=y0; y<y1; y+=2) for (let x=x0; x<x1; x+=2) {
      const i=(y*W+x)*4, r=d[i]/255, gg=d[i+1]/255, b=d[i+2]/255;
      sum[0]+=r; sum[1]+=gg; sum[2]+=b; n++;
      const mx=Math.max(r,gg,b), mn=Math.min(r,gg,b);
      if (mx > 0.22 && mx-mn > 0.12) {
        bright++;
        if (r > gg && r > b) { warm++; warmSum[0]+=r; warmSum[1]+=gg; warmSum[2]+=b; warmN++; }
        else if (b > r && b > gg) { cool++; coolSum[0]+=r; coolSum[1]+=gg; coolSum[2]+=b; coolN++; }
      }
    }
    const avg = (s,k) => s.map(v => +(v/Math.max(1,k)).toFixed(4));
    window.__flameFrames = window.__flameFrames || {};
    window.__flameFrames.__last = { data: d, W, H };
    return { frame: a.status().frame, frameMs: p.frameMs ?? null, api: a.status().api, avg: avg(sum,n), colored: bright, warm, cool,
      warmAvg: avg(warmSum,warmN), coolAvg: avg(coolSum,coolN), width: W, height: H,
      look: { changed: a.look().colourGraph.changed, ramp: a.look().colourGraph.ramp, source: a.look().colourGraph.ramp_source, scale: a.look().colourGraph.ramp_scale, flameRamp: a.look().flameRamp ?? null } };
  });
  const fallback = await sample();
  await page.evaluate(() => { window.__flameFrames.base = window.__flameFrames.__last; });
  await page.screenshot({ path: `${outDir}/v0.64.0-item2-${phase}-fallback-${mode}-1440x900.png` });
  const wired = await page.evaluate(() => {
    const a = window.__openember;
    const render = a.nodeList().find(n => n.type === "render").id;
    const ramp = a.addNode("colour_ramp");
    a.unlinkNodes(ramp, render);
    a.linkNodes(ramp, render);
    return { rampId: ramp, renderId: render };
  });
  // edit saved project stops via file open
  const saved = await page.evaluate(() => window.__openember.saveProject());
  const project = JSON.parse(saved);
  const rampNode = project.document.graph.nodes.find(n => n.type === "colour_ramp");
  const setStops = async (stops, tag) => {
    const p = JSON.parse(JSON.stringify(project));
    const rn = p.document.graph.nodes.find(n => n.type === "colour_ramp");
    rn.stops = stops; rn.channel = "age"; rn.age_field = false;
    const path = `/tmp/i2_v064_${phase}_${mode}_${tag}.ember`;
    writeFileSync(path, JSON.stringify(p));
    await page.setInputFiles("#file-open", path);
    await page.waitForTimeout(900);
    await page.click("#btn-reset");
    await page.waitForTimeout(400);
    await page.evaluate(() => window.__openember.stepFrames(30));
    return sample();
  };
  const redBlue = await setStops([{ at: 0, color: [1, 0, 0] }, { at: 1, color: [0, 0, 1] }], "redblue");
  await page.evaluate(() => { window.__flameFrames.red = window.__flameFrames.__last; });
  await page.screenshot({ path: `${outDir}/v0.64.0-item2-${phase}-wired-redblue-${mode}-1440x900.png` });
  const greenYellow = await setStops([{ at: 0, color: [0, 1, 0] }, { at: 1, color: [1, 1, 0] }], "greenyellow");
  await page.evaluate(() => { window.__flameFrames.green = window.__flameFrames.__last; });
  await page.screenshot({ path: `${outDir}/v0.64.0-item2-${phase}-wired-greenyellow-${mode}-1440x900.png` });
  const diffs = await page.evaluate(() => {
    const F = window.__flameFrames;
    const diff = (A, B) => {
      const d = A.data, e = B.data, W = A.W, H = A.H;
      const x0 = Math.floor(W*0.15), x1 = Math.floor(W*0.85), y0 = Math.floor(H*0.15), y1 = Math.floor(H*0.95);
      let changed = 0, sum = 0, n = 0, maxd = 0;
      for (let y=y0; y<y1; y+=2) for (let x=x0; x<x1; x+=2) {
        const i=(y*W+x)*4;
        const dr=Math.abs(d[i]-e[i])/255, dg=Math.abs(d[i+1]-e[i+1])/255, db=Math.abs(d[i+2]-e[i+2])/255;
        const mx=Math.max(dr,dg,db); if (mx > 0.031) changed++; if (mx>maxd) maxd=mx;
        sum += (dr+dg+db)/3; n++;
      }
      return { changed, meanAbs: +(sum/n).toFixed(5), maxDelta: +maxd.toFixed(4) };
    };
    return { fallbackVsRedBlue: diff(F.base, F.red), fallbackVsGreenYellow: diff(F.base, F.green), redBlueVsGreenYellow: diff(F.red, F.green) };
  });
  results.push({ mode, errors, fallback, redBlue, greenYellow, diffs });
  await ctx.close();
}
await browser.close();
writeFileSync(`/tmp/i2_v064_${phase}.json`, JSON.stringify(results, null, 2));
console.log(JSON.stringify(results.map(r => ({ mode: r.mode, errors: r.errors, diffs: r.diffs, fallbackWarmAvg: r.fallback.warmAvg, redBlueWarmAvg: r.redBlue.warmAvg, greenYellowAvg: r.greenYellow.avg, redBlueAvg: r.redBlue.avg })), null, 2));
