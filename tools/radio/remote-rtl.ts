// The /radio page's RTL-SDR, for webrtlsdr: an RtlDevice that is not on this
// computer's USB but on hermes-1, reached through the panel's /sdr/iq socket.
//
// The panel bridges that socket to the annex radio broker over SSH. The broker
// runs rtl_tcp on its jail's loopback, so this speaks rtl_tcp: unsigned 8-bit
// IQ arrives after a 12-byte "RTL0" header, and each setting goes out as a
// 5-byte command. The broker drops any command that would put the passband in
// a refused band; this file checks first, so the page can say why.
//
// tallow code (not upstream); built into app/vendor/radioreceiver.js by tools/radio/build.mjs.

import { RadioError, RadioErrorType } from "@jtarrio/webrtlsdr/errors.js";
import {
  DirectSampling,
  RtlDevice,
  RtlDeviceProvider,
  SampleBlock,
} from "@jtarrio/webrtlsdr/rtlsdr/rtldevice.js";

/** Bands nobody may listen to in the US (47 CFR 15.121): cellular uplink and downlink. */
const REFUSED: Array<[number, number, string]> = [
  [824e6, 849e6, "cellular uplink"],
  [869e6, 894e6, "cellular downlink"],
];
const TUNER_MIN = 24e6;
const TUNER_MAX = 1766e6;
/** The broker's rates: the radioreceiver set, up to 2.4 MS/s (the stream crosses SSH and the LAN). */
export const RATES: number[] = (() => {
  const set = new Set<number>([256000]);
  for (let r = 1024000; r <= 2400000; r += 256000) set.add(r);
  for (let r = 960000; r <= 2400000; r += 192000) set.add(r);
  return [...set].sort((a, b) => a - b);
})();
/** At most this much IQ waits in the browser; older samples are dropped to keep latency low. */
const MAX_QUEUED = 6 * 1024 * 1024;
const HEADER = 12;

/** Why a center frequency and sample rate may not be used, or null. */
export function passbandProblem(freq: number, rate: number): string | null {
  if (freq < TUNER_MIN || freq > TUNER_MAX) {
    return `${(freq / 1e6).toFixed(3)} MHz is outside the tuner's 24-1766 MHz`;
  }
  const lo = freq - rate / 2;
  const hi = freq + rate / 2;
  for (const [a, b, why] of REFUSED) {
    if (lo <= b && hi >= a) {
      return `${a / 1e6}-${b / 1e6} MHz (${why}) is off limits, and this tuning's passband (${(lo / 1e6).toFixed(3)}-${(hi / 1e6).toFixed(3)} MHz) touches it`;
    }
  }
  return null;
}

function command(cmd: number, value: number, signed = false): Uint8Array {
  const frame = new Uint8Array(5);
  const view = new DataView(frame.buffer);
  frame[0] = cmd;
  if (signed) view.setInt32(1, value);
  else view.setUint32(1, value >>> 0);
  return frame;
}

type Waiter = { bytes: number; resolve: (b: SampleBlock) => void; reject: (e: unknown) => void };

/** One live session at a time; reconnects (same settings) if the broker's session cap ends it. */
export class RemoteRtlDevice implements RtlDevice {
  private freq = 100e6;
  private rate = 1024000;
  private gain: number | null = null;
  private ppm = 0;
  private ws: WebSocket | null = null;
  private opening: Promise<void> | null = null;
  private chunks: Uint8Array[] = [];
  private queued = 0;
  private headerLeft = HEADER;
  private waiters: Waiter[] = [];
  private closing = false;
  private reconnects = 0;

  async setSampleRate(rate: number): Promise<number> {
    if (!RATES.includes(rate)) {
      const max = RATES[RATES.length - 1] / 1e6;
      throw new RadioError(
        `${rate / 1e6} MS/s is not available over the network; pick a rate up to ${max} MS/s in Settings.`,
        RadioErrorType.TunerError,
      );
    }
    const why = passbandProblem(this.freq, rate);
    if (why) throw new RadioError(why, RadioErrorType.TunerError);
    this.rate = rate;
    this.send(command(0x02, rate));
    this.drop();
    return rate;
  }

  async setFrequencyCorrection(ppm: number): Promise<void> {
    this.ppm = Math.max(-200, Math.min(200, Math.round(ppm)));
    this.send(command(0x05, this.ppm, true));
  }

  getFrequencyCorrection(): number {
    return this.ppm;
  }

  async setGain(gain: number | null): Promise<void> {
    this.gain = gain;
    if (gain === null) {
      this.send(command(0x03, 0));
    } else {
      this.send(command(0x03, 1));
      this.send(command(0x04, Math.max(0, Math.min(500, Math.round(gain * 10)))));
    }
  }

  getGain(): number | null {
    return this.gain;
  }

  async setCenterFrequency(freq: number): Promise<number> {
    const why = passbandProblem(freq, this.rate);
    if (why) throw new RadioError(why, RadioErrorType.TunerError);
    this.freq = Math.round(freq);
    this.send(command(0x01, this.freq));
    this.drop();
    return this.freq;
  }

  async setDirectSamplingMethod(_method: DirectSampling): Promise<void> {
    // The app asks for direct sampling at start-up (its default for HF), and only uses it
    // below 28.8 MHz. The remote tuner cannot do HF, and setCenterFrequency already refuses
    // anything under 24 MHz with a message, so the request itself is accepted and ignored.
  }

  getDirectSamplingMethod(): DirectSampling {
    return DirectSampling.Off;
  }

  async enableBiasTee(enable: boolean): Promise<void> {
    if (enable) {
      throw new RadioError(
        "The bias tee stays off on the hermes-1 radio (it would power the antenna port).",
        RadioErrorType.TunerError,
      );
    }
  }

  isBiasTeeEnabled(): boolean {
    return false;
  }

  async resetBuffer(): Promise<void> {
    this.drop();
    // The radio is shared (sweeps, decodes, the den agent). A job that has just ended can still
    // hold it for a moment, so a "busy" answer is retried for a few seconds before it is an error.
    for (let attempt = 0; ; attempt++) {
      if (this.ws) return;
      try {
        await this.open();
        return;
      } catch (e) {
        this.opening = null;
        if (attempt >= 6 || !/busy/i.test(String((e as Error).message))) throw e;
        await new Promise((r) => setTimeout(r, 1000));
      }
    }
  }

  readSamples(length: number): Promise<SampleBlock> {
    return new Promise((resolve, reject) => {
      this.waiters.push({ bytes: length * 2, resolve, reject });
      this.serve();
    });
  }

  async close(): Promise<void> {
    this.closing = true;
    this.ws?.close(1000);
    this.ws = null;
    this.fail(new RadioError("The radio was stopped.", RadioErrorType.UsbTransferError));
  }

  private open(): Promise<void> {
    if (this.opening) return this.opening;
    this.closing = false;
    const q = new URLSearchParams({
      freq_hz: String(this.freq),
      rate: String(this.rate),
      ppm: String(this.ppm),
    });
    if (this.gain !== null) q.set("gain", String(Math.round(this.gain * 10)));
    const url = `${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/sdr/iq?${q}`;
    this.opening = new Promise<void>((resolve, reject) => {
      const ws = new WebSocket(url);
      ws.binaryType = "arraybuffer";
      let started = false;
      ws.onmessage = (ev) => {
        if (typeof ev.data === "string") {
          // The panel speaks text only to report why there is no stream.
          let msg = ev.data;
          try {
            msg = JSON.parse(ev.data).error ?? msg;
          } catch {}
          const err = new RadioError(String(msg), RadioErrorType.UsbTransferError);
          if (!started) reject(err);
          this.fail(err);
          return;
        }
        if (!started) {
          started = true;
          this.reconnects = 0;
          resolve();
        }
        this.take(new Uint8Array(ev.data as ArrayBuffer));
      };
      ws.onclose = () => {
        if (this.ws === ws) this.ws = null;
        this.opening = null;
        if (!started) {
          reject(new RadioError("Could not reach the hermes-1 radio.", RadioErrorType.UsbTransferError));
          return;
        }
        if (!this.closing && this.reconnects < 3) {
          // The broker caps a session at 30 minutes; pick up where it left off.
          this.reconnects += 1;
          this.headerLeft = HEADER;
          setTimeout(() => this.open().catch((e) => this.fail(e)), 500 * this.reconnects);
        } else if (!this.closing) {
          this.fail(new RadioError("The radio stream ended.", RadioErrorType.UsbTransferError));
        }
      };
      this.ws = ws;
      this.headerLeft = HEADER;
    });
    return this.opening;
  }

  private send(frame: Uint8Array) {
    if (this.ws && this.ws.readyState === WebSocket.OPEN) this.ws.send(frame);
  }

  private take(bytes: Uint8Array) {
    if (this.headerLeft > 0) {
      const skip = Math.min(this.headerLeft, bytes.length);
      this.headerLeft -= skip;
      bytes = bytes.subarray(skip);
      if (bytes.length === 0) return;
    }
    this.chunks.push(bytes);
    this.queued += bytes.length;
    while (this.queued > MAX_QUEUED && this.chunks.length > 1) {
      this.queued -= this.chunks.shift()!.length;
    }
    this.serve();
  }

  private serve() {
    while (this.waiters.length && this.queued >= this.waiters[0].bytes) {
      const w = this.waiters.shift()!;
      const out = new Uint8Array(w.bytes);
      let at = 0;
      while (at < w.bytes) {
        const head = this.chunks[0];
        const n = Math.min(head.length, w.bytes - at);
        out.set(head.subarray(0, n), at);
        at += n;
        if (n === head.length) this.chunks.shift();
        else this.chunks[0] = head.subarray(n);
      }
      this.queued -= w.bytes;
      w.resolve({ frequency: this.freq, data: out.buffer, directSampling: false });
    }
  }

  private drop() {
    this.chunks = [];
    this.queued = 0;
  }

  private fail(err: unknown) {
    const waiting = this.waiters;
    this.waiters = [];
    for (const w of waiting) w.reject(err);
  }
}

/** Hands webrtlsdr's Radio the hermes-1 device instead of a WebUSB stick. */
export class RemoteRtlProvider implements RtlDeviceProvider {
  private device: RemoteRtlDevice | null = null;

  async get(): Promise<RtlDevice> {
    this.device = new RemoteRtlDevice();
    return this.device;
  }
}
