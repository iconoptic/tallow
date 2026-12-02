# RTL-SDR on hermes-1

The panel page `/sdr` (menu tile Radio). The dongle is not on this host. hermes-1, the den's annex box, runs a receive-only radio broker in a no-network jail. This panel reaches it only by `ssh` with its own key. hermes-1's `authorized_keys` forces that key to `relay.py --stream` (the broker's socket, nothing else) and accepts it only from this host. The broker is not in this repo. Nothing the page sends is written onto `tallow-iot`.

## Link

`~/.config/tallow/sdr/` (mode `0600`) holds four files: `id_ed25519`, `known_hosts`, `target`, and `api-key`. `tallowd panel` loads them with `SdrLink::standard` (`host/tallowd/src/panel/sdr.rs`). A preview passes no link, even when the files exist. A request never becomes part of the ssh command line. ssh is `/usr/bin/ssh` with `-F /dev/null`, `IdentitiesOnly=yes`, `BatchMode=yes`, `StrictHostKeyChecking=yes`, and that `known_hosts` file.

When the four files are missing, or the process is a preview, `GET /sdr` still serves the page. The API and `/sdr/iq` answer 404 `the hermes-1 radio is not set up on this panel`. A link failure is 503 `{"error": ...}`.

`sdr-run.sh` on hermes-1 lives in the annex checkout, not this repo. It stays up, waits while the RTL-SDR is missing, and rebinds the bubblewrap jail when the USB node's path or inode changes. The jail bind-mounts that node. A broker that exits while the same node is still there ends the service. `broker.py` `device()` decodes `rtl_test` as UTF-8 with `errors=replace`, and a probe exception returns JSON instead of dropping the status request. The page shows "hermes-1 radio: dongle unplugged" when status has no tuner, and "hermes-1 radio offline" on a link failure. The dot off asks every 3 seconds. A tuner, or the radio busy, asks every 20 seconds.

## Monitor display

hermes-1 is also the den's sub-agent host (`~/Projects/hermes/annex`, the staged sources and README). Its "subagents" are three systemd user services of the account `hermes`: `annex-llm` (llama.cpp router, GPU chat models), `annex-aux` (CPU router: embeddings, rerank, ASR, OCR) and `annex-sdr` (this radio broker). Each runs in a no-network bubblewrap jail. There is no Podman on it. Written 2026-12-01 and not run on hermes-1.

- `tools/agent_stats.py --annex-emit PATH` is the sampler (`SAMPLER_ANNEX`). It runs as `hermes` outside the jails and only reads: each service's cgroup (up, CPU, memory against its `MemoryMax`), the router's child `llama-server` processes (a loaded model is a child with `--port` and `--model`), the amdgpu sysfs (busy, VRAM, GTT, temps), the dongle in `/sys/bus/usb`, the laptop's CPU, memory, temps (`coretemp`, `k10temp`, NVMe), battery, disk and network, and the last 256 KB of each `~/annex/log/*.log`. From the log it takes only numbers per router child: `n_ctx_slot`, `n_tokens`, and whether a task is running (`slot ... | task N | ...` lines). It opens no socket, holds no API key and never calls the routers (`--no-slots` stays). Once a second it writes the newest JSON line to `/run/tallow-annex/sample.json`, mode `0644`. The log format is taken from the llama.cpp source at `~/Projects/llama.cpp`, which is older than the deployed `b12855`; if a line changes, the context bar drops out and the rest stays.
- `tools/agent_stats.py --laptop` is hermes-1's own screen (`--no-den --no-host --annex-file /run/tallow-annex/sample.json`): the GPU block (with the shared GTT pool, the real limit on this APU), each service up or DOWN, each loaded model working or loaded, and one context bar per model with a known depth. It reads only that file, so its account has no key to the den, the annex sockets, or `hermes`' home. A sample older than 4 s shows `annex waiting`. With `TERM=linux` it draws shades and half blocks, because the console font has no eighth blocks.
- The panel host gets the same sample over ssh: with no flags, `agent_stats.py` starts `Den(annex_argv(), script=None)` when `~/.config/tallow/annex/` holds `target`, `id_ed25519` and `known_hosts`. That key is forced to `/usr/local/libexec/tallow-annex-stream`, which prints the file once a second (`restrict`, `from=192.168.86.3`). `--no-annex` skips it.
- `tools/setup_hermes1_monitor.sh install [--sampler-user hermes]` (root, on hermes-1, beside a copy of `agent_stats.py`) creates the `monitor` user with a locked password and no groups, boots to `multi-user.target` (no display manager; the old target is saved), autologins `monitor` on tty1 where the login shell execs the monitor, installs `tallow-annex-sampler.service` (read-only: `ProtectSystem=strict`, `ProtectHome=read-only`, no capabilities, `AF_UNIX` only, `IPAddressDeny=any`, `MemoryMax=256M`; checked as a transient user unit on the workstation), and makes logind ignore the lid and idle (`--keep-lid` skips that). `status` and `uninstall` are in its header.
- Tests: `tools/tests/test_agent_stats.py` (not in `mesh.sh check`).

### Jail isolation fix (2026-12-01)

Found while reading the staged sources: before this, `sandbox.sh` and `sdr-run.sh` all bound the same writable `~/annex/run/` and the whole `~/annex/etc/`. The radio broker decodes signals from the air, so it is the jail most exposed to attacker-chosen input. From it:

1. it could delete `llm.sock` and bind its own; the den's relay connects by path, so it would receive every chat request (with the API key in the `Authorization` header) and could answer with text for the agent to act on;
2. it could connect to `llm.sock` and `aux.sock` directly, with the API key it holds for authenticating the den;
3. every model jail could read `radio-api-key`, which opens the live IQ stream, and could reach `sdr.sock`;
4. the shared `cache/` held Mesa's compiled GPU shaders, so the CPU router, which parses untrusted documents and audio, could write code the GPU router later loads.

Now each service has `run/<name>/` and, for the model routers, `cache/<name>/`, and a jail binds only its own. A model jail gets only `api-key` and its own `models-gpu.ini` or `models-cpu.ini` (not `radio-api-key`, not the fetch manifests). `relay.py` connects to `run/<name>/<name>.sock`; `run/` is mode `0700`. The staged copies are fixed (originals in `annex/backups/jail-isolation-20261201/`), and `annex/lenovo-side/bin/annex-harden.sh apply` migrates a running annex; `check` lists what each jail sees. `sandbox.sh` was run here against a stand-in `llama-server`: each jail listed only its own config and could not see the other's socket. Not applied on hermes-1 (no shell there beyond the forced commands).

Left as they are: the broker still holds the same `api-key` the den uses (the den proxy sends one key for every channel; a separate radio key for the den would change `annex-proxy.py`), and the jails bind `/sys/devices` read-only, which shows the laptop's hardware identifiers. The GPU render node in the model jail is the usual GPU-compute exposure.

## Page

`app/sdr_page.html`, included by `pages::sdr_page`. A logged-out visitor on the house LAN gets 303 to `/login`, the same rule as the other pages ([govee](govee-h7020.md)). The agent socket answers 404: `page` and the radio routes call `lan_only`. `GET /vendor/radioreceiver.js` needs the browser cookie: 401 without it, 404 on the socket. The panel tests in `host/tallowd/src/panel/tests.rs` cover that login, the missing link, and the menu tile. `tools/tests/panel_contract.py` does not call these routes.

The live receiver is Jacobo Tarrío's Radio Receiver (Apache-2.0), built into `app/vendor/radioreceiver.js`. `tools/radio/remote-rtl.ts` replaces WebUSB with `/sdr/iq`. Rebuild, from the header of `tools/radio/build.mjs`:

```bash
node tools/radio/build.mjs
node tools/radio/build.mjs --keep   # keep the temp dir and print its path
```

The clone is `references/sdr/radioreceiver`, pinned in `tools/references.lock`, plus `references/sdr/webrtlsdr`. `./tools/clone_references.sh` fetches both. The bundle's version line is in `app/vendor/VERSIONS.tsv`.

The header drawers call the broker. The dongle does one job at a time, so the live receiver stops first. A job accepts only the fields in this table; any other name is 400 `unknown fields: ...`. The seconds in parentheses are how long the panel waits for ssh, not the capture length.

| Drawer | Route | Fields |
| --- | --- | --- |
| Survey | `POST /api/sdr/scan` | `start_mhz`, `stop_mhz`, `seconds`, `step_khz`, `gain`, `ppm` (170 s) |
| Decode | `POST /api/sdr/analyze` | `freq_mhz`, `seconds`, `gain`, `ppm` (150 s). The capture is 250 kS/s |
| Sky | `POST /api/sdr/adsb` | `seconds`, `gain`, `ppm` (170 s). Aircraft transponders at 1090 MHz |
| Sensors | `POST /api/sdr/decode` | `freq_mhz`, `seconds`, `gain`, `ppm` (350 s) |

`GET /api/sdr/status` waits 30 s. `gain` is tenths of a dB, 0–500; omitted means automatic. `ppm` is −200..200.

`GET /sdr/iq` is the live WebSocket. `freq_hz` is required. `rate` defaults to `1024000`. `gain` and `ppm` are optional. The panel bridges it to the broker's `POST /sdr/iq` upgrade, which runs `rtl_tcp` in the jail. IQ bytes go to the browser as binary messages. A 5-byte command comes back only for frequency, sample rate, gain mode, gain, gain index, and ppm. A session lasts at most 1800 s. More than 20 refused commands ends it.

Text decoded off the air is inserted as text. The page treats it as untrusted.

## Limits

The tuner is 24–1766 MHz. A passband that touches 824–849 MHz or 869–894 MHz is refused here, and the broker checks again (47 CFR 15.121). An analyze job checks the whole 250 kHz window, not only the center. Live rates are the Radio Receiver set, up to 2.4 MS/s. The dongle does not transmit.

## Checks

Headers of the two scripts:

```bash
NODE_PATH=<dir with playwright-core> node tools/radio/browser_check.mjs [--url http://192.168.86.3:8765] [--mhz 101.1] [--mode WBFM] [--seconds 12] [--shots DIR] [--drawer survey|sky|sensors]
NODE_PATH=<playwright-core dir> node tools/radio/browser_decode.mjs --canned result.json --expect "HELLO TALLOW" [--shots DIR]
```

`browser_check.mjs` logs in with `secrets/panel/password` and does not print it. It opens `/sdr` and measures the audio the receiver schedules. `browser_decode.mjs` stubs `/api/sdr/analyze` with a canned result and does not open the radio.
