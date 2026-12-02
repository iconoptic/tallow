#!/usr/bin/env node
// Exercise the /sdr Decode tab in headless Chromium against a canned analyzer result (no radio needed).
//   NODE_PATH=<playwright-core dir> node tools/radio/browser_decode.mjs --canned result.json --expect "HELLO TALLOW" [--shots DIR]
// Checks: no page errors, the verdict and tabs render, the expected text is in the Bytes hex dump,
// flipping Invert changes the bytes and flipping it back restores them, and decoded text is never parsed as HTML.
import { createRequire } from "node:module";
import * as fs from "node:fs";
import * as path from "node:path";
import { fileURLToPath } from "node:url";
const require = createRequire(import.meta.url);
const { chromium } = require("playwright-core");
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const arg = (n, d) => { const i = process.argv.indexOf(`--${n}`); return i > 0 ? process.argv[i + 1] : d; };
const URL_BASE = arg("url", "http://192.168.86.3:8765"), CANNED = arg("canned"), EXPECT = arg("expect", ""), SHOTS = arg("shots", "");
let canned = JSON.parse(fs.readFileSync(CANNED, "utf8"));
if (process.argv.includes("--inject")) canned.rtl433.events.push({ model: "<img src=x onerror=window.__pwned=1>", id: "<script>window.__pwned=1</script>" });

const password = fs.readFileSync(path.join(ROOT, "secrets/panel/password"), "utf8").replace(/\n$/, "");
const browser = await chromium.launch({ args: ["--no-sandbox"] });
const page = await (await browser.newContext({ viewport: { width: 1280, height: 900 } })).newPage();
const errors = [];
page.on("pageerror", (e) => errors.push(e.message));
page.on("dialog", async (d) => { errors.push("dialog: " + d.message()); await d.dismiss(); });
await page.route("**/api/sdr/analyze", (r) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(canned) }));
await page.goto(`${URL_BASE}/login`);
await page.fill('input[name="password"]', password);
await Promise.all([page.waitForNavigation(), page.click('button[type="submit"]')]);
await page.goto(`${URL_BASE}/sdr`);
await page.waitForSelector("radioreceiver-main");
await page.click('.tabs button[data-panel="decode"]');
await page.fill("#d-freq", "433.92");
await page.click("#d-go");
await page.waitForSelector(".verdict", { timeout: 20000 });
const shot = async (n) => { if (SHOTS) { fs.mkdirSync(SHOTS, { recursive: true }); await page.screenshot({ path: path.join(SHOTS, n) }); } };
await shot("d1-verdict.png");
const out = {};
out.verdict = await page.textContent(".verdict");
out.tabs = await page.$$eval(".rtabs button", (b) => b.map((x) => x.textContent));
await page.click('.rtabs button:has-text("Bytes")');
const dumpText = async () => (await page.$$eval("pre.hex", (p) => p.map((x) => x.textContent).join("\n")));
out.dump = await dumpText();
await shot("d2-bytes.png");
// A dump wraps its ASCII column every 16 bytes: rejoin the rows of each burst (the offset restarts at 0000).
const groups = [];
for (const line of out.dump.split("\n")) { if (line.startsWith("0000")) groups.push(""); if (groups.length) groups[groups.length - 1] += line.slice(55); }
out.ascii = groups.map((g) => g.slice(0, 60));
out.hasExpected = !EXPECT || groups.some((g) => g.includes(EXPECT));
await page.check('label:has-text("Invert") input');
const inverted = await dumpText();
out.invertChanges = inverted !== out.dump;
await page.uncheck('label:has-text("Invert") input');
out.restored = (await dumpText()) === out.dump;
await page.selectOption("#v-off", "3");
out.offsetChanges = (await dumpText()) !== out.dump;
await shot("d3-offset.png");
for (const t of ["Protocols", "Messages", "Analyzer", "Signal"]) { await page.click(`.rtabs button:has-text("${t}")`); out["tab_" + t] = (await page.textContent(".rpanel")).length; if (t === "Protocols") await shot("d4-protocols.png"); }
await shot("d5-signal.png");
out.pwned = await page.evaluate(() => !!window.__pwned);
out.errors = errors;
console.log(JSON.stringify(out, null, 1).replace(/"dump": "[^]*?",\n/, (m) => m.slice(0, 160) + '…",\n'));
await browser.close();
const bad = [];
if (errors.length) bad.push("page errors: " + errors.join("; "));
if (!out.hasExpected) bad.push(`expected text "${EXPECT}" not in the hex dump`);
if (!out.invertChanges) bad.push("Invert did not change the bytes");
if (!out.restored) bad.push("un-inverting did not restore the bytes");
if (out.pwned) bad.push("decoded text was executed as HTML");
console.log(bad.length ? "PROBLEMS:\n- " + bad.join("\n- ") : "decode UI OK");
process.exit(bad.length ? 1 : 0);
