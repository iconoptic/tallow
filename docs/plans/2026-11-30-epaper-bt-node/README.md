# E-paper Bluetooth audio desk unit

One small battery-powered desk unit. It plays audio from this host over Bluetooth, shows now-playing and status on a 1.54" e-paper screen, and keeps the receiver's three buttons as transport controls. Tasks here are sized for **Grok 4.7 with a 256k context**: one task per fresh session, each with a short, named reading list.

The user added this scope on 2026-11-30. It is a speaker and a display, not a light, camera, or printer. It does not open the door to other audio or home-automation work. Integration with the tallow app is out of scope. [contract.md](contract.md) is written so that integration is one more sender later.

## Parts

| Part | Role | Used |
| --- | --- | --- |
| Seeed Studio XIAO ESP32-S3 | Display node. Wi-Fi + BLE 5 only, 3.3 V logic, USB-C, LiPo pads | Yes |
| LAFVIN 1.54" e-paper module | 200×200 black and white, HAT-style board, 8-pin header (VCC GND DIN CLK CS DC RST BUSY), BS jumper | Yes |
| Bluetooth receiver board (teardown) | A2DP sink, 3 buttons, 250 mAh 3.7 V LiPo (602025), USB-C charging, 3.5 mm out | Yes |
| ItsyBitsy 32u4, Teensy 4.0 | No radio, or no use | No |

Two parts are unidentified until the bench: the e-paper controller (printed on the panel's ribbon) and the receiver's Bluetooth SoC. The first one picks the display driver, so [U1](user-actions.md#u1-read-the-display-controller) comes before any display task.

## Shape

```text
 rustlan (this host)                                      the desk unit
 ┌─────────────────────────────┐   Bluetooth Classic    ┌────────────────────┐
 │ BlueZ ── PipeWire sink      │── A2DP audio ─────────▶│ receiver board      │── 3.5 mm
 │      ◀── AVRCP buttons ─────│◀──────────────────────│ (3 buttons, LiPo)   │
 │ player (MPRIS)              │                        └────────────────────┘
 │ tools/desk_status.py        │   HTTP POST :8090      ┌────────────────────┐
 │  (user service)             │── tallow-iot, 10.87.0.x▶│ XIAO ESP32-S3       │── SPI ──▶ e-paper
 └─────────────────────────────┘   status JSON          │ firmware/desk       │
                                                         └────────────────────┘
```

Two independent paths. The audio path never touches the XIAO, which has no Bluetooth Classic and cannot be an A2DP source. The status path never touches the receiver. Either can be down while the other works.

## Decisions

| # | Decision | Source and reason |
| --- | --- | --- |
| D1 | Audio goes server → receiver over A2DP. The XIAO is not in it. | Settled in the planning note. The S3 is BLE only. |
| D2 | The receiver's buttons reach the host as AVRCP. The XIAO needs no wiring for them in v1. | Settled in the planning note. |
| D3 | The XIAO is the only controller. | Settled in the planning note. |
| D4 | **The host pushes status to the device. The device does not poll.** | Changed from the planning note. The `tallow-iot` zone drops everything from a device to this host except DHCP, DNS, and NTP, and tallow's rule forbids opening a path in. The panel already dials cams in this direction. |
| D5 | The XIAO joins **`tallow-iot`** with a reserved address and an allowed MAC. It never joins the house SSID. | Proposed, from `.cursor/rules/iot-network-isolation.mdc`. |
| D6 | The XIAO runs **no mesh key, no ESP-NOW, and no Bluetooth**. It is a Wi-Fi station like a cam, and nothing more. | Proposed. It keeps the key out of a second image and `CONFIG_BT_ENABLED=n` frees RAM. |
| D7 | Firmware is **Rust on ESP-IDF**, built in the cam's pinned image. Logic lives in `firmware/desk-core` (host-testable). | Proposed. Matches `firmware/cam` and gives `tools/mesh.sh` something to gate on. |
| D8 | The receiver pairs on the **TP-Link UB500 (`2357:0604`)**, not the Realtek combo. | Proposed. The combo is the access point and the IoT Bluetooth seed, and [`setup_iot_ble.sh`](../../../tools/setup_iot_ble.sh) keeps it not pairable. The user confirms in [U3](user-actions.md#u3-confirm-the-audio-adapter). |
| D9 | The host bridge is Python in `tools/desk_status.py`. It uses `dbus-fast`, which `bleak` already installs, and the stdlib. | Proposed. No new dependency. |
| D10 | Wi-Fi password and the bearer token live in gitignored `firmware/desk/secrets.yaml`. The host side lives in gitignored `data/desk/config.json`, mode `0600`. | Proposed. Same handling as the cam's `secrets.yaml`. |
| D11 | Hand-wiring buttons to the XIAO is **optional** and only changes what the unit does locally. | The tap cannot report to the host (D4). See [contract.md](contract.md#optional-the-events-route-phase-p5). |

## What changed from the planning note

| Planning note | Here | Reason |
| --- | --- | --- |
| The XIAO polls a host bridge | The host pushes, and the XIAO serves `POST /v1/status` | D4 |
| "Buttons arrive as MPRIS media keys" | BlueZ turns AVRCP into **uinput key events**. A desktop session maps those keys to a player. This host may run no such session, so [C5](c-host.md#c5-check-the-button-path) checks, and builds a handler only if nothing else handles them | MPRIS is the player's interface. The key events are a different layer |
| Pair "on the host" | A script under `tools/` pairs one named MAC on the audio adapter. Nobody runs `bluetoothctl pair` by hand | `.cursor/rules/host-config-scripts.mdc` and the whitelist rule |
| Button events in the host doc | None in v1. `GET /v1/events` is optional | D4, D11 |
| Display library unnamed | `epd-waveshare` and `embedded-graphics`, with a hand-written driver as the fallback | [B5](b-firmware.md#b5-display-driver) |

## Tiers

| Tier | Model | Use for |
| --- | --- | --- |
| **Grok** | Grok 4.7, with the effort named on the task (`low`, `med`, `high`, `xhigh`) | Tasks with an exact spec and a check that proves them |
| **Sonnet** | Sonnet 5.5 | Signed OTA, and anything the task marks as parsing or authenticating bytes with no pattern to copy |
| **You** | The person | Soldering, flashing, pairing, anything on the bench, any `sudo` |

## Context budget (Grok 4.7, 256k)

- **One task per fresh session.** Do not carry a session into the next task. Each chunk file is self-contained on purpose.
- **Reading order:** [agent-brief.md](../rust-conversion/agent-brief.md) (about 100 lines), "Rules for this run" below, your task, then only the files its **Read** line names.
- **Large files you must not open whole:** `tools/mesh.sh` (over 1,200 lines), `tools/setup_iot_ap.sh`, `docs/01-bluetooth-server-hardware-and-proxies.md`, `docs/devices/keyestudio-mb0200-s3-cam.md`, and `firmware/cam/src/ota.rs`. Use `grep -n` for the function, then read about 60 lines around it. A task that needs a section says its anchor.
- **Cap tool output.** Pipe builds and test runs through `tail -40`, and keep a log in the scratchpad when you need more. Never `cat` a lock file, a `target/` tree, or a build log.
- **Stop at about 150k tokens used.** Write what is done and what is next under the task's heading as `**Progress (date):**`, leave the tree compiling, and stop. A second session picks it up from that note.
- **Do not read** `references/`, `archive/`, or other plans unless the task names a path in them.

## Rules for this run

- Read [agent-brief.md](../rust-conversion/agent-brief.md) first. Its rules apply, except where this list says otherwise. Its tier table is superseded by the one above, and its unsafe list gains only the files a task names.
- **One agent, one task, in the order below.** Nothing runs in parallel, because the tasks share one working tree.
- **Run `tools/mesh.sh check --fast` before and after every task.** Paste the real output. If it fails before you start, stop. After B1 it also covers `firmware/desk-core`.
- **Never** commit, flash, open a serial port, or dial a `10.87.0.x` address. Never run `tools/mesh.sh flash`, `desk-flash`, `monitor`, `backup`, `bench`, `daemon run`, `daemon gatt`, `daemon ota`, `cam-flash`, `cam-push`, or `tools/fleetd.sh`.
- **Never** run a command that changes Bluetooth, PipeWire, firewalld, systemd, NetworkManager, or `/etc`. That includes `bluetoothctl pair`, `trust`, `connect`, `power`, `remove`, `systemctl`, `wpctl set-*`, and `setup_iot_ap.sh`. Write the script. The user runs it. Read-only queries (`bluetoothctl show`, `bluetoothctl devices`, `wpctl status`, `systemctl --user status`) are fine.
- **Never read or print** `firmware/desk/secrets.yaml`, `data/desk/`, `firmware/cam/secrets.yaml`, `firmware/mesh/mesh.key`, `firmware/mesh/ota.key`, `secrets/`, `data/panel/`, or `data/mesh/`. A build that needs a secret fails clearly if it is missing, and reports nothing from it. Tests build their own fixtures.
- **The XIAO is an ESP32-S3.** `tools/fleetd.sh` and `cam-flash` treat every new S3 as a cam. The user marks the XIAO's MAC external with `tools/mesh.sh cam-yield <mac>` ([U2](user-actions.md#u2-keep-the-fleet-tools-off-the-xiao)) before the board goes on USB. Nothing here runs `ports --read` or `identify`.
- **No new dependency that a task does not name.** The named ones are `serde`, `serde_json`, `embedded-graphics`, `epd-waveshare`, and `embedded-hal`. Record each resolved version in the device note.
- **No mesh code in the desk crates.** Do not path-depend on `firmware/mesh/core`, and do not read `mesh.key`.
- **Never invent a value.** Pin numbers, refresh limits, controller commands, and battery figures come from this plan, from the vendor document in `references/vendor/`, or from a measurement the user pastes. If none exists, keep the stated default, mark it `unverified`, and say so in the report.
- **Mark each task** `**Done (date).**` in its chunk file, or `**Code done (date), not run on hardware.**` when a bench check remains, with the commands run and their results.
- **Update the device note** [`docs/devices/epaper-bt-node.md`](../../devices/epaper-bt-node.md) when a task changes behaviour ([A1](a-hardware.md#a1-write-the-device-note) creates it). Record only what was measured, with the date.
- **A stop is a good result.** Report the blocker in the brief's report format.

Start each task with this prompt:

> Read `docs/plans/rust-conversion/agent-brief.md`, then "Context budget" and "Rules for this run" in `docs/plans/2026-11-30-epaper-bt-node/README.md`. Do task <ID> in its chunk file. Do only that task.

## Order

| Task | What | Tier | Blocked by |
| --- | --- | --- | --- |
| A1 | Write the device note: pins, wiring, power (done) | Grok `low` | |
| B1 | Scaffold `firmware/desk-core` and `firmware/desk`, and the `tools/mesh.sh desk-*` commands (done) | Grok `high` | |
| B2 | Status parser and sanitiser | Grok `med` | B1 |
| C1 | `tools/setup_desk_audio.sh`: adapter, pair one MAC, forget | Grok `med` | |
| C2 | Bridge core: build a status from player and link state | Grok `med` | |
| B3 | Screen layout and golden frames | Grok `high` | B2 |
| B4 | Refresh policy | Grok `high` | B2 |
| C3 | Bridge I/O: D-Bus readers and the push loop | Grok `high` | C2 |
| C4 | Install the bridge as a user service, and the AP steps | Grok `low` | C3 |
| B5 | Display driver | Grok `high` | B1, B3, [U1](user-actions.md#u1-read-the-display-controller) |
| B6 | Wi-Fi station and the HTTP server | Grok `high` | B1, B2 |
| B7 | Main loop: join the pieces | Grok `med` | B3, B4, B5, B6 |
| C5 | Check the button path, and handle it if nothing does | Grok `high` | C1, [U5](user-actions.md#u5-pair-and-listen) |
| B8 | Local button handling (optional) | Grok `med` | B7, [U6](user-actions.md#u6-measure-the-button-nodes-optional) |
| B9 | Signed OTA (optional) | Sonnet | B7 |
| D1 | Docs and status | Grok `low` | all the others |

A1 and B1 are done (2026-11-30). The device note is [epaper-bt-node.md](../../devices/epaper-bt-node.md). `tools/mesh.sh desk-check` passed (one host test). `tools/mesh.sh check` passed, and its desk clippy and firmware build used a throwaway secrets file. `desk-flash` wrote the scaffold to `44:bd:8d:ed:58:c0` on 2026-11-30 (358,368 bytes, otadata erased). The serial log was not read. The next firmware task is B2. C1–C4 are written and not run on the hardware or the bus (2026-11-30). C5 is blocked on the U5 paste. [U2](user-actions.md#u2-keep-the-fleet-tools-off-the-xiao) is done: `44:bd:8d:ed:58:c0` is `yielded-58c0`.

[d-build.md](d-build.md) groups these into phases with an exit test each. [user-actions.md](user-actions.md) has the bench and `sudo` steps.

## Files

| Chunk | Contents |
| --- | --- |
| [contract.md](contract.md) | The HTTP/JSON status contract |
| [a-hardware.md](a-hardware.md) | Wiring, power, assembly, the device note |
| [b-firmware.md](b-firmware.md) | Crates, parser, layout, refresh policy, driver, network, main loop, optional buttons and OTA |
| [c-host.md](c-host.md) | Pairing script, the bridge, the service, the button path |
| [d-build.md](d-build.md) | Phases, exit tests, risks, open questions |
| [review-2026-12-01.md](review-2026-12-01.md) | Design and code review: what was fixed, what is open |
| [user-actions.md](user-actions.md) | Your steps |
