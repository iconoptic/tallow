# Ender 3 on Klipper, as a tallow satellite

The user's Ender 3 (Creality V4.2.2 board, **GD32F303** MCU) moves from Marlin to Klipper on a Raspberry Pi 4 (32 GB card). The plan this replaces was written without tallow in view. This directory adapts it. One implementer takes one task.

The user added this scope on 2026-11-18. It is the first device in tallow that is not a light or a camera. It does not open the door to other home-automation domains.

## Decisions (settled 2026-11-18)

| # | Decision | Why |
| --- | --- | --- |
| S1 | **The Pi is a LAN satellite host, not a `tallow-iot` station.** It sits on the house LAN over Ethernet. Its own nftables lets only `rustlan` reach ports 22, 80, and 7125. The slicer runs on rustlan ([MEASURED.md](../../../printer/ender3/MEASURED.md)). | Klipper and Moonraker are open firmware the user builds, with no vendor cloud. Inside `tallow-iot`, the Pi would get no updates and would need a WebSocket reverse proxy for Mainsail in `tallowd`. A0 records the new host class in docs/04 and the isolation rule. |
| S2 | **No tailnet.** Mainsail and Moonraker stay on the LAN. | Matches "never exposed to the public internet". A tailnet can be its own phase later. |
| S3 | **The printer cam is a tallow S3 cam**, through the panel's cams proxy. (Changed 2026-11-21: the user also plugged in a USB webcam, served by Crowsnest. It is on `/printer` as a `via: crowsnest` cam and in Mainsail. On 2026-11-24 `camtune` sharpens that USB camera on port 8080 and Crowsnest no longer starts ustreamer ([printer cam](../../../docs/devices/creality-ender3-v422.md#printer-cam)).) | The cams already serve MJPEG, and the panel already shares one connection per cam. |
| S4 | **Keep the stock 12864 LCD** and its `[display]` section. | Local status and a physical knob. Costs nothing. |
| S5 | **MCU: GD32F303.** Build as STM32F103, with "Disable SWD at startup" **on**. | Read off the chip by the user. |
| S6 | **Printing never depends on `rustlan`.** `rustlan` runs the panel, GPU jobs, and agents. It only reads printer status, and never streams moves. | The pasted plan's "host hiccup kills the print" risk. |
| S7 | **`tallowd` reads Moonraker with GETs only**, from a fixed allowlist, and never sends G-code or a POST. | Moonraker has no read-only role, so the limit has to live in tallow's code. |
| S8 | **Config lives in this repo** under `printer/ender3/`. `tools/printer.sh` validates it offline, pushes it to the Pi, and pulls back what `SAVE_CONFIG` writes. | A diff review in git, like the rest of tallow. It replaces `klipper-backup` and a separate git repo on the Pi. |
| S9 | **Updates are manual**, and never during a print. After any Klipper update, rebuild and reflash the MCU if Mainsail reports a version mismatch. | A Klipper host ahead of its MCU refuses to start. |

## What changed from the pasted plan

| Pasted plan | Here | Reason |
| --- | --- | --- |
| Host: Pi, Wyse, or rustlan | Pi 4 only. `rustlan` (this machine) never hosts Klipper | S6 |
| Tailscale/Headscale in Phase 1 | Dropped | S2 |
| Moonraker `trusted_clients` "limited to your subnets" | Exact host addresses. MainsailOS's default includes `10.0.0.0/8`, which covers `10.87.0.0/24` | S1. A broad range also trusts any LAN box |
| Port 80 not mentioned | Port 80 is the real gate. nginx proxies `/websocket` to Moonraker from `127.0.0.1`, which is always trusted. The firewall on the Pi decides who can drive the printer | Moonraker sees every Mainsail client as localhost |
| `git init` in `~/printer_data/config` on the Pi | Source in `printer/ender3/` here. `printer.sh pull` after every `SAVE_CONFIG` | S8 |
| Batch-mode validation on the Pi | Batch mode in a pinned rootless Podman container on `rustlan`, at the Pi's Klipper commit (`tools/printer.sh validate`), and also on the Pi | Matches `tools/mesh.sh`. Agents never need the Pi to check a config |
| Crowsnest webcam | A tallow S3 cam on `tallow-iot`, seen on tallow's `/printer` page. Mainsail's own webcam panel is an optional later task | S3. A Mainsail page on the Pi's origin cannot send the panel's `SameSite=Strict` cookie, so embedding needs its own scoped token (G2) |
| Mobileraker in Phase 6 | Not recommended | Its push notifications go through Firebase, a vendor cloud |
| Obico on rustlan | Later, optional (G3) | Fine on `rustlan`, because a stall there does not stop a print. It runs on the GPU, beside the panel |
| "Home dashboard via Moonraker API" | Planned: tallow `/printer` page with read-only status (F1–F3) | The panel is the house's front door |
| SD card "8 GB or less" | The 32 GB card is the Pi's. The flash card is a separate card. If there is no small one, the 64 GB card becomes one 4 GiB FAT32 partition ([U3](user-actions.md#u3-prepare-the-flash-card)) | Both cards are needed at once: the firmware is built on the running Pi |
| Not mentioned | USB 5 V backfeed from the Pi keeps the board half-alive with the PSU off ([risks](#risks-added-for-tallow)) | Common on CH340 boards |

The pasted plan's menuconfig answers, probe pins, calibration order, and Katapult warnings stand, and the chunk files carry them.

## Shape

```text
 house LAN                                         tallow-iot (10.87.0.0/24, no WAN)
 ┌──────────────┐  GET only (S7)  ┌──────────────┐        ┌───────────────┐
 │ rustlan      │───────────────▶│ printer Pi 4  │        │ toby-cam-N     │
 │ tallowd panel│                 │ MainsailOS    │        │ (printer cam)  │
 │  /printer    │◀── browsers     │ nginx :80     │        └──────▲────────┘
 │  /cams       │                 │ Moonraker 7125│               │ panel dials 8080
 └──────┬───────┘                 │ Klipper       │               │
        └─────────────────────────┼───────────────┼───────────────┘
                                  │ USB (CH340)   │
 rustlan (slicer)   ─ upload ───▶ │               │
                                  └──────┬────────┘
                                         ▼
                                  Ender 3, V4.2.2, GD32F303
```

Only `rustlan` passes the Pi's firewall. The slicer runs on rustlan ([MEASURED.md](../../../printer/ender3/MEASURED.md)). Phones see the printer through tallow's `/printer` page.

## Tiers

| Tier | Model | Use for |
| --- | --- | --- |
| **Grok** | Grok 4.7, with the effort named on the task (`low`, `med`, `high`, `xhigh`) | Tasks with an exact spec and a check that proves them |
| **Sonnet** | Sonnet 5.5 | Values that can crash a nozzle or heat the wrong thing, code that parses network bytes with no pattern to copy, new auth surface, and the live bring-up guide |
| **You** | The person | Anything at the printer, flashing, imaging, running scripts with `sudo` on the Pi |

## Rules for this run

- Read [agent-brief.md](../rust-conversion/agent-brief.md) first. Its rules apply, except where this list says otherwise.
- **One agent, one task, in the order below.** Nothing runs in parallel, except C1 and D2, which the order marks.
- **Run `tools/mesh.sh check --fast` before and after any task that touches `host/`, `app/`, or `tools/tests/`.** Paste the real output. If it fails before you start, stop. Printer-only tasks run `tools/printer.sh validate`.
- **The Pi.** An agent may reach the Pi over SSH only when the task's **Pi** line says so, and only for what that line allows: `none`, `read` (status, files, logs), or `build` (C1). An agent never:
  - sends G-code, or any POST to Moonraker, or opens Mainsail's console;
  - restarts Klipper, Moonraker, or the Pi;
  - writes to `~/printer_data/config` on the Pi (`tools/printer.sh push` is the user's command);
  - runs `sudo` on the Pi;
  - flashes the MCU, or touches `/dev/serial/by-id/*` on the Pi.
- **The tallow rules still hold.** Never dial a `10.87.0.x` address, never open a serial port on `rustlan`, never restart the panel, and never read `secrets/`, `data/panel/`, or `data/mesh/`. Tests build their own fixtures.
- **Never invent a pin or a value.** Keep the stock value and flag it. A config value the plan does not give comes from the stock Klipper file or from `printer/ender3/MEASURED.md`, and nowhere else.
- **Mark each task** `**Done (date).**` in its chunk file, with the commands run and their result.
- **A stop is a good result.**

Start each task with this prompt:

> Read `docs/plans/rust-conversion/agent-brief.md`, then "Rules for this run" in `docs/plans/2026-11-18-ender3-klipper/README.md`. Do task <ID> in its chunk file. Do only that task.

Sonnet tasks in [e-bringup.md](e-bringup.md) use their own prompt, given there.

## Order

| # | Task | Chunk | Tier | Pi | Blocked by |
| --- | --- | --- | --- | --- | --- |
| 1 | A0 Record the satellite host class | [a-foundation.md](a-foundation.md) | Grok `med` | none | |
| 2 | A1 Device note and repo map | [a-foundation.md](a-foundation.md) | Grok `low` | none | |
| 3 | A2 `printer/ender3/` and `tools/printer.sh` skeleton | [a-foundation.md](a-foundation.md) | Grok `med` | none | A1 |
| 4 | B1 Pi hardening script | [b-pi-host.md](b-pi-host.md) | Grok `high` | none | A2 |
| 5 | B2 Pi verify command (done) | [b-pi-host.md](b-pi-host.md) | Grok `med` | read | B1, user U1–U2 |
| 6 | C1 Build the MCU firmware on the Pi (done) | [c-firmware.md](c-firmware.md) | Grok `med` | build | B2 |
| 7 | D1 Offline validation container (done) | [d-config.md](d-config.md) | Grok `high` | read | C1 |
| 8 | D2 Write `printer.cfg` and `macros.cfg` (stopped) | [d-config.md](d-config.md) | **Sonnet** | read | D1, user U0 measurements. Can run while the user flashes (U4) |
| 9 | D3 Push and pull with a drift check (done) | [d-config.md](d-config.md) | Grok `xhigh` | read | D1 |
| 10 | E1 Bring-up and calibration guide (live) | [e-bringup.md](e-bringup.md) | **Sonnet** | read | D2, D3, U4, U5 |
| 11 | E2 Slicer profile | [e-bringup.md](e-bringup.md) | Grok `low` | none | E1 step 7 |
| 12 | F1 Read-only Moonraker client in `tallowd` | [f-panel.md](f-panel.md) | **Sonnet** | none | A2 (code can start before the printer works) |
| 13 | F2 `/printer` page and route | [f-panel.md](f-panel.md) | Grok `high` | none | F1 |
| 14 | F3 Printer cam on `/printer` | [f-panel.md](f-panel.md) | Grok `med` | none | F2, user U7 |
| 15 | F4 Contract and docs pass | [f-panel.md](f-panel.md) | Grok `med` | none | F3 |
| — | G1–G5 Later and optional | [g-later.md](g-later.md) | named there | named there | user approval each |

F1 to F3 need no printer. They can run any time after A2, and they test against a fake Moonraker.

B2, C1, D1, and D3 are done (2026-11-18). D2 stopped before writing `printer.cfg`. `tools/printer.sh status` exits 0. `fw-fetch`, `validate`, `push`, and `pull` are built. Homes: [Host](../../devices/creality-ender3-v422.md#host), [Firmware build](../../devices/creality-ender3-v422.md#firmware-build), and [Config](../../devices/creality-ender3-v422.md#config). Machine, probe, network, and slicer are in [MEASURED.md](../../../printer/ender3/MEASURED.md). `push` was not run. `PRINTER_SERIAL` is in the host note. No board was flashed.

The user's steps are in [user-actions.md](user-actions.md). The one-go sheet for the next session is [tonight.md](tonight.md).

## Risks added for tallow

The pasted plan's risk table still applies. These are new:

| Risk | Mitigation |
| --- | --- |
| **USB 5 V backfeed.** The Pi powers the board's 5 V rail through the CH340 cable. With the PSU off, the MCU and LCD stay half-alive, Klipper connects, and heaters read nonsense. | U5: a USB cable or adapter with the 5 V line cut, or tape over the 5 V pin. Try it before E1. |
| **Pi undervoltage** while it feeds the printer's USB and the card. | Official 5.1 V 3 A supply. B2 reports `vcgencmd get_throttled`, and anything but `0x0` is a stop. |
| **Card wear on 32 GB.** Klipper logs and G-code uploads write all day. | A high-endurance card if available. B2 reports whether `log2ram` is active. G5 images the card from `rustlan` once calibration is done. 64 GB is not needed. |
| **`trusted_clients` too wide.** | B1 writes exact addresses. B2 fails on any CIDR wider than `/32`, except `127.0.0.1`. |
| **An agent on `rustlan` holds a full-power path to the printer.** `rustlan` is on the Pi's allowlist, and Moonraker has no read-only role. | S7 in code, the agent rules above, and F1's allowlist test. The panel's agent socket gets no printer route in this plan. |
| **The GD32F303 and Katapult.** There are few reports for this pair, and with SWD disabled at startup, recovery needs connect-under-reset. | G1 is prepare-only, needs an ST-Link on hand, and the user's approval. |
