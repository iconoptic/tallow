#!/usr/bin/env node
// Drive the live /sdr page in headless Chromium and measure what the user would hear.
//
//   NODE_PATH=<dir with playwright-core> node tools/radio/browser_check.mjs [--url http://192.168.86.3:8765]
//        [--mhz 101.1] [--mode WBFM] [--seconds 12] [--shots DIR] [--drawer survey|sky|sensors]
//
// Logs in with secrets/panel/password (never printed), opens /sdr, presses the receiver's
// Play button, and instruments Web Audio: AudioContext state, how many buffers were scheduled,
// their RMS, how often one started late (an underrun, heard as a click), and the lead time.
// Exits 1 when no audio was scheduled, the context stayed suspended, or the signal was silent.
import { createRequire } from "node:module";
import * as fs from "node:fs";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright-core");
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const arg = (n, d) => { const i = process.argv.indexOf(`--${n}`); return i > 0 ? process.argv[i + 1] : d; };
const URL_BASE = arg("url", "http://192.168.86.3:8765");
const MHZ = Number(arg("mhz", "101.1"));
const MODE = arg("mode", "WBFM");
const SECONDS = Number(arg("seconds", "12"));
const SHOTS = arg("shots", "");
const DRAWER = arg("drawer", "");
const WAV = arg("wav", "");
const VIA = arg("via", "play");   // "play": press the receiver's Play; "decode": Decode the frequency, then click Listen to it

const password = fs.readFileSync(path.join(ROOT, "secrets/panel/password"), "utf8").replace(/\n$/, "");
const browser = await chromium.launch({ args: ["--no-sandbox"] });
const ctx = await browser.newContext({ viewport: { width: 1280, height: 800 } });
const page = await ctx.newPage();
const logs = [];
page.on("console", (m) => logs.push(`[${m.type()}] ${m.text()}`));
page.on("pageerror", (e) => logs.push(`[pageerror] ${e.message}\n${(e.stack || "").split("\n").slice(0, 8).join("\n")}`));
page.on("dialog", async (d) => { logs.push(`[dialog] ${d.message()}`); await d.dismiss(); });

// Web Audio instrumentation, installed before any page script runs.
await ctx.addInitScript(() => {
  const stats = { pcm: [], contexts: [], starts: 0, late: 0, rmsSum: 0, rmsMax: 0, leadSum: 0, leadMin: 1e9, samples: 0, clicks: 0 };
  window.__audio = stats;
  const NativeAC = window.AudioContext;
  window.AudioContext = class extends NativeAC {
    constructor(...a) { super(...a); stats.contexts.push(this); }
  };
  const start = AudioBufferSourceNode.prototype.start;
  AudioBufferSourceNode.prototype.start = function (when, ...rest) {
    try {
      const ac = this.context, buf = this.buffer;
      stats.starts++;
      const lead = (when ?? 0) - ac.currentTime;
      stats.leadSum += lead; stats.leadMin = Math.min(stats.leadMin, lead);
      if (lead < 0) stats.late++;
      const d = buf.getChannelData(0);
      if (stats.pcm.length < 4000) stats.pcm.push(Array.from(d, (v) => Math.round(v * 32767)));
      let s = 0, prev = d[0];
      for (let i = 0; i < d.length; i++) {
        s += d[i] * d[i];
        if (Math.abs(d[i] - prev) > 0.5) stats.clicks++;   // a 0.5 step between samples is a click
        prev = d[i];
      }
      const rms = Math.sqrt(s / d.length);
      stats.rmsSum += rms; stats.rmsMax = Math.max(stats.rmsMax, rms); stats.samples += d.length;
    } catch (e) { stats.error = String(e); }
    return start.call(this, when, ...rest);
  };
});

// Log in.
await page.goto(`${URL_BASE}/login`);
await page.fill('input[name="password"]', password);
await Promise.all([page.waitForNavigation(), page.click('button[type="submit"]')]);
await page.goto(`${URL_BASE}/sdr`, { waitUntil: "load" });
await page.waitForSelector("radioreceiver-main");
await page.waitForTimeout(1500);
const shot = async (name) => { if (SHOTS) { fs.mkdirSync(SHOTS, { recursive: true }); await page.screenshot({ path: path.join(SHOTS, name) }); } };
await shot("1-loaded.png");
if (DRAWER) { await page.click(`.tabs button[data-panel="${DRAWER}"]`); await page.waitForTimeout(500); await shot(`2-drawer-${DRAWER}.png`); }

// Tune the way the survey does, then press Play like a user (or get there through Decode > Listen).
if (VIA === "decode") {
  await page.click('.tabs button[data-panel="decode"]');
  await page.fill("#d-freq", String(MHZ)); await page.selectOption("#d-secs", "6"); await page.click("#d-go");
  await page.waitForSelector(".verdict", { timeout: 90000 });
  await shot("3a-decoded.png");
  await page.click('button:has-text("Listen to it")');
} else {
  await page.evaluate(([mhz, scheme]) => window.dispatchEvent(new CustomEvent("tallow-tune", { detail: { hz: Math.round(mhz * 1e6), scheme } })), [MHZ, MODE]);
  await page.waitForTimeout(300);
  await page.click("#start");
}
const t0 = Date.now();
await page.waitForTimeout(4000);
await shot("3-playing.png");
await page.waitForTimeout(Math.max(0, SECONDS * 1000 - (Date.now() - t0)));
const r = await page.evaluate(() => {
  const a = window.__audio;
  return {
    contexts: a.contexts.length, state: a.contexts[0]?.state, sampleRate: a.contexts[0]?.sampleRate,
    scheduled: a.starts, late: a.late, clicks: a.clicks, seconds: +(a.samples / 48000).toFixed(1),
    pcm: undefined, rmsAvg: +(a.rmsSum / Math.max(1, a.starts)).toFixed(4), rmsMax: +a.rmsMax.toFixed(4),
    leadAvgMs: +(1000 * a.leadSum / Math.max(1, a.starts)).toFixed(0), leadMinMs: +(1000 * a.leadMin).toFixed(0), error: a.error,
  };
});
await shot("4-end.png");
if (WAV) {
  const pcm = await page.evaluate(() => window.__audio.pcm.flat());
  const buf = Buffer.alloc(44 + pcm.length * 2);
  buf.write("RIFF", 0); buf.writeUInt32LE(36 + pcm.length * 2, 4); buf.write("WAVEfmt ", 8); buf.writeUInt32LE(16, 16);
  buf.writeUInt16LE(1, 20); buf.writeUInt16LE(1, 22); buf.writeUInt32LE(48000, 24); buf.writeUInt32LE(96000, 28); buf.writeUInt16LE(2, 32); buf.writeUInt16LE(16, 34);
  buf.write("data", 36); buf.writeUInt32LE(pcm.length * 2, 40);
  pcm.forEach((v, i) => buf.writeInt16LE(Math.max(-32768, Math.min(32767, v)), 44 + i * 2));
  fs.writeFileSync(WAV, buf);
  console.log(`wrote ${WAV}: ${(pcm.length / 48000).toFixed(1)} s`);
}
console.log(JSON.stringify(r));
for (const l of logs.filter((l) => !/Download the React|favicon/.test(l)).slice(0, 12)) console.log(l);
await browser.close();
const seconds = SECONDS - 4;
const problems = [];
if (!r.contexts) problems.push("no AudioContext was created");
else if (r.state !== "running") problems.push(`AudioContext is ${r.state}, not running`);
if (!r.scheduled) problems.push("no audio buffers were scheduled");
else {
  if (r.seconds < seconds * 0.6) problems.push(`only ${r.seconds} s of audio in ${seconds} s (starved)`);
  if (r.rmsAvg < 0.005) problems.push("audio is silent");
  if (r.rmsAvg > 0.7 || r.clicks > 500) problems.push(`audio is clipping or harsh (rms ${r.rmsAvg}, ${r.clicks} hard steps): wrong demodulator?`);
  if (r.late > r.scheduled * 0.02) problems.push(`${r.late} of ${r.scheduled} buffers started late (underruns)`);
}
console.log(problems.length ? "PROBLEMS:\n- " + problems.join("\n- ") : "audio OK");
process.exit(problems.length ? 1 : 0);
