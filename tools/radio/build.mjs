#!/usr/bin/env node
// Build app/vendor/radioreceiver.js: Jacobo Tarrío's Radio Receiver app (Apache-2.0,
// references/sdr/radioreceiver at the revision in tools/references.lock) with its WebUSB
// device swapped for tools/radio/remote-rtl.ts, the hermes-1 radio behind /sdr/iq.
//
//   node tools/radio/build.mjs            build into a temp dir, write app/vendor/radioreceiver.js
//   node tools/radio/build.mjs --keep     keep the temp dir (prints its path)
//
// Steps: copy the clone (no .git) into a temp dir; `npm ci --ignore-scripts` from its own
// package-lock.json (exact versions, integrity-checked); apply the three edits below to
// the clone's files and stop if any of them no longer matches; bundle
// src/tallow/entry.ts with the clone's own esbuild + esbuild-plugin-tsc (the Lit
// decorators need it). No service worker, no WebUSB. Prints the sha256 and the dependency
// versions for app/vendor/VERSIONS.tsv.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "../..");
const CLONE = path.join(ROOT, "references/sdr/radioreceiver");
const OUT = path.join(ROOT, "app/vendor/radioreceiver.js");
const KEEP = process.argv.includes("--keep");

// The edits: [file in the clone, what to find, what to put instead, why]. Each must match exactly once.
const MAIN = "src/apps/radioreceiver/main.ts";
const EDITS = [
  [
    MAIN,
    `import { ConfigProvider, loadConfig } from "./config.js";`,
    `import { ConfigProvider, loadConfig } from "./config.js";\nimport { RemoteRtlProvider } from "../../tallow/remote-rtl.js";`,
    "import the hermes-1 device",
  ],
  [
    MAIN,
    `    this.radio = new Radio(\n      new RtlProvider(),`,
    `    this.radio = new Radio(\n      new RtlProvider(new RemoteRtlProvider()),`,
    "use it instead of WebUSB",
  ],
  [
    MAIN,
    `    this.radio.addEventListener("radio", (e) => this.onRadioEvent(e));`,
    `    this.radio.addEventListener("radio", (e) => this.onRadioEvent(e));
    // tallow: the page's survey and decode drawers drive the receiver through the app's own logic.
    window.addEventListener("tallow-tune", (e: Event) => {
      const d = (e as CustomEvent).detail || {};
      if (typeof d.scheme === "string") {
        const m = this.availableModes.get(d.scheme);
        if (m !== undefined) this.setMode(m);
      }
      if (typeof d.hz === "number" && isFinite(d.hz)) this.setTunedFrequency(d.hz);
    });
    // Stop the stream (frees the dongle for a decode job); start it again (a click's own gesture).
    window.addEventListener("tallow-stop", () => {
      this.radio.stop();
      this.stopWakelock();
    });
    window.addEventListener("tallow-start", () => {
      this.bandwidth = this.radio.getSampleRate();
      this.radio.start();
      this.startWakelock();
    });`,
    "let the page tune and stop it",
  ],
  [
    MAIN,
    `    this.frequency = newFreq;\n    this.configProvider.update((cfg) => {`,
    `    this.frequency = newFreq;
    window.dispatchEvent(
      new CustomEvent("tallow-freq", {
        detail: { hz: newFreq.center + newFreq.offset, center: newFreq.center, scheme: this.mode.scheme },
      }),
    );
    this.configProvider.update((cfg) => {`,
    "tell the page which frequency is tuned",
  ],
  [
    MAIN,
    `      case "started":\n        this.playing = true;`,
    `      case "started":\n        window.dispatchEvent(new CustomEvent("tallow-playing", { detail: { playing: true } }));\n        this.playing = true;`,
    "tell the page the stream started",
  ],
  [
    MAIN,
    `      case "stopped":\n        this.playing = false;`,
    `      case "stopped":\n        window.dispatchEvent(new CustomEvent("tallow-playing", { detail: { playing: false } }));\n        this.playing = false;`,
    "tell the page the stream stopped",
  ],
  [
    "node_modules/@jtarrio/signals/dist/players/audioplayer.js",
    `options?.timeBuffer || 0.05`,
    `options?.timeBuffer || 0.15`,
    "150 ms of audio ahead instead of 50 ms: the stream crosses SSH and the LAN, so it has jitter",
  ],
];

function sh(cmd, args, cwd) {
  return execFileSync(cmd, args, { cwd, stdio: ["ignore", "pipe", "inherit"], encoding: "utf8" });
}

if (!fs.existsSync(path.join(CLONE, "package-lock.json"))) {
  console.error(`missing ${CLONE}; run ./tools/clone_references.sh`);
  process.exit(1);
}
const rev = sh("git", ["-C", CLONE, "rev-parse", "HEAD"]).trim();
const work = fs.mkdtempSync(path.join(os.tmpdir(), "tallow-radio-"));
try {
  fs.cpSync(CLONE, work, { recursive: true, filter: (src) => !src.split(path.sep).includes(".git") });
  console.log(`radioreceiver ${rev.slice(0, 12)} -> ${work}`);
  sh("npm", ["ci", "--ignore-scripts", "--no-audit", "--no-fund", "--loglevel=error"], work);

  for (const [file, find, put, why] of EDITS) {
    const target = path.join(work, file);
    const text = fs.readFileSync(target, "utf8");
    const count = text.split(find).length - 1;
    if (count !== 1) {
      console.error(`edit "${why}" matched ${count} times in ${file}; the upstream file changed, so update tools/radio/build.mjs`);
      process.exit(1);
    }
    fs.writeFileSync(target, text.replace(find, () => put));
  }
  fs.mkdirSync(path.join(work, "src/tallow"), { recursive: true });
  fs.copyFileSync(path.join(HERE, "remote-rtl.ts"), path.join(work, "src/tallow/remote-rtl.ts"));
  fs.writeFileSync(path.join(work, "src/tallow/entry.ts"), `import "../apps/radioreceiver/main.js";\n`);

  const script = `
    import * as esbuild from "esbuild";
    import esbuildPluginTsc from "esbuild-plugin-tsc";
    await esbuild.build({
      entryPoints: ["src/tallow/entry.ts"], outfile: "out/radioreceiver.js", bundle: true, minify: true,
      format: "esm", target: "es2022", treeShaking: true, legalComments: "eof",
      plugins: [esbuildPluginTsc({ force: true })],
    });`;
  fs.writeFileSync(path.join(work, "tallow-build.mjs"), script);
  sh("node", ["tallow-build.mjs"], work);

  const built = fs.readFileSync(path.join(work, "out/radioreceiver.js"));
  const banner = `/* radioreceiver.js for tallow's /sdr page. Built by tools/radio/build.mjs from
   jtarrio/radioreceiver ${rev} with @jtarrio/webrtlsdr, @jtarrio/signals and lit,
   plus tools/radio/remote-rtl.ts (the hermes-1 device).
   Radio Receiver, webrtlsdr and signals: Copyright 2013 Google LLC, 2024-2026 Jacobo Tarrio Barreiro,
   licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0);
   modified for tallow (WebUSB device replaced). lit: BSD-3-Clause, notices at the end. */\n`;
  fs.writeFileSync(OUT, Buffer.concat([Buffer.from(banner), built]));
  const sha = createHash("sha256").update(fs.readFileSync(OUT)).digest("hex");
  const lock = JSON.parse(fs.readFileSync(path.join(work, "package-lock.json"), "utf8")).packages;
  const v = (n) => lock[`node_modules/${n}`]?.version ?? "?";
  console.log(`wrote ${path.relative(ROOT, OUT)} (${(fs.statSync(OUT).size / 1024).toFixed(0)} KiB)`);
  console.log(`sha256 ${sha}`);
  console.log(`versions: radioreceiver ${rev.slice(0, 12)}, @jtarrio/webrtlsdr ${v("@jtarrio/webrtlsdr")}, ` +
              `@jtarrio/signals ${v("@jtarrio/signals")}, lit ${v("lit")}, esbuild ${v("esbuild")}`);
} finally {
  if (KEEP) console.log(`kept ${work}`);
  else fs.rmSync(work, { recursive: true, force: true });
}
