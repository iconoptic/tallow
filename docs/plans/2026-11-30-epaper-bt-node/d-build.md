# D: Build plan

Phases, in order. Each ends with an exit test that someone can run. A phase is not done until its test passes on the real hardware, which only you can run. Agent tasks end at "code done" and the exit test is the hand-off.

| Phase | Tasks | Exit test |
| --- | --- | --- |
| [P0](#p0-bench-identification) | U1, U2, U3, U7, A1 | The controller and the SoC are named in the device note. The XIAO's MAC is yielded |
| [P1](#p1-host-audio-path) | C1, U5, C5 | Sound plays from the host through the receiver, and the button path is classified |
| [P2](#p2-display-bring-up) | B1, B2, B3, B4, B5, U8, U9 | The panel shows the bring-up screen and ten partial updates, and the log has refresh times |
| [P3](#p3-status-path) | B6, B7, C2, C3, C4, U4, U10 | A track change shows on the panel within 10 seconds. A still track causes no redraw |
| [P4](#p4-controls) | C5 (code, if needed), B8, U6 | The receiver's buttons control the player |
| [P5](#p5-harden) | B9 (optional), D1 | A day of use with no manual step, and the measured figures are in the note |

P1 and P2 do not depend on each other. Run P1 first, because it needs no firmware and settles the largest unknown: whether the receiver's buttons do anything.

## P0 Bench identification

1. [U1](user-actions.md#u1-read-the-display-controller): the display controller, the supply range, and the BS jumper side.
2. [U2](user-actions.md#u2-keep-the-fleet-tools-off-the-xiao): the XIAO's MAC, and `cam-yield`.
3. [U3](user-actions.md#u3-confirm-the-audio-adapter) and [U7](user-actions.md#u7-decide-the-xiao-power).
4. [A1](a-hardware.md#a1-write-the-device-note): the device note.

**Exit:** `docs/devices/epaper-bt-node.md` names the controller (or says unreadable), and `tools/mesh.sh fleet` shows the XIAO's MAC as yielded.

## P1 Host audio path

1. C1 writes the script. The user runs it in [U5](user-actions.md#u5-pair-and-listen).
2. C5 classifies the button path from U5's paste.

**Exit:** audio plays through the receiver from a normal player on this host, and `docs/devices/epaper-bt-node.md` records one of three cases for the buttons: handled by the session, needs `desk_buttons.py`, or the receiver sends no AVRCP.

## P2 Display bring-up

1. B1 to B4 are host-only. `tools/mesh.sh desk-check` is their gate.
2. B5 adds the driver and the bring-up image. [U9](user-actions.md#u9-flash-the-bring-up-image) flashes it.

**Exit:** the panel shows the border and `tallow desk`, then ten counter updates by partial refresh, then sleeps. The log lines give full and partial durations, which go in the note. Ghosting after ten partials is described in the note, with a photo if you like.

## P3 Status path

1. C2 and C3 build the bridge. B6 and B7 build the receiving end.
2. C4 installs the bridge. U4 and U10 do the network and flash steps.

**Exit, all three:**

- A track change shows on the panel in 10 seconds or less (stopwatch from the player's change). Write down the time.
- Ten minutes of a paused track with the bridge running: `curl http://<device>:8090/v1/health` shows `draws_full` and `draws_partial` unchanged after the first, while `posts` rises about 40.
- Stop the bridge. After about a minute the status bar shows `NO HOST` and the panel does not redraw again until the bridge returns.

## P4 Controls

Receiver buttons already work through AVRCP if C5 found key events and something acts on them. This phase is the work C5 may have found. [B8](b-firmware.md#b8-local-button-handling-optional) is optional: it gives the unit a local long-press (a forced full refresh) and nothing else, because a button on the XIAO cannot report to the host.

**Exit:** play, pause, next, and previous on the receiver each change the player's state, and the screen follows within 10 seconds.

## P5 Harden

1. Run the unit for a day on its real power. Record how long the cell lasts if it is on a cell, and the Wi-Fi reconnect behaviour after the AP restarts.
2. Measure and record, with dates: full refresh time, partial refresh time, current draw while idle and while refreshing if you have a meter, and what the LAFVIN documentation says about refresh intervals and storage. Replace the starting constants in [b-firmware.md](b-firmware.md#refresh-rules) in `Limits` only if a measurement says to.
3. Decide about OTA ([B9](b-firmware.md#b9-signed-ota-optional)). Without it, an update is a USB flash.
4. D1 reconciles the docs.

**Exit:** the note holds the measured figures and a short "Not done" list, and no step needs a laptop.

## D1 Docs and status

- **Tier:** Grok 4.7 `low`.
- **Needs:** every other task you are going to do is marked done.
- **Read:** `docs/devices/epaper-bt-node.md`, the order table in [README.md](README.md#order), `.cursor/rules/docs-before-summary.mdc`, and in `AGENTS.md` only the "Where to look for what" rows for the cam and the printer (to copy their style).
- **Files:** `docs/devices/epaper-bt-node.md`, this directory's chunk files (status marks), `AGENTS.md` (the real file; `CLAUDE.md` links to it, so never edit through the link), `README.md`.
- **Do:** Mark each task's real state in its chunk file. Add one row to the "Where to look for what" table in `AGENTS.md`: the device note, `firmware/desk-core`, `firmware/desk`, `tools/desk_status.py`, `tools/setup_desk_audio.sh`, and the `tools/mesh.sh desk-*` commands, saying what was built and what was only run on the host. Add the device to the root `README.md` catalog the same way its other devices appear. State plainly what has and has not run on hardware. Run the docs-before-summary check from `.cursor/rules/docs-before-summary.mdc`. The working tree already holds uncommitted changes from other work: touch only the lines this plan adds.
- **Done when:** `tools/mesh.sh check --fast` passes and every link in the new files resolves.
- **Stop if:** `AGENTS.md` has changed in a way that moves the table.

## Risks

| Risk | Effect | What the plan does |
| --- | --- | --- |
| The e-paper controller is unknown (IL3829 against SSD1681) | The wrong init sequence draws nothing, or noise | U1 comes before B5, and B5 takes no command byte from memory |
| The receiver sends no AVRCP, or only on long press | The buttons do nothing on the host | C5 classifies it from a real `evtest` paste before any code |
| This host runs no session that maps media keys | AVRCP key events go unused | C5, with a small handler only if needed |
| `fleetd` or `cam-flash` meets the XIAO on USB | The cam image is flashed over it | U2 yields its MAC first, and the run rules forbid those commands |
| The XIAO cannot reach a host service | A poll design would not work | D4: the host pushes. The `tallow-iot` zone passes only DHCP, DNS, and NTP |
| Refreshing too often damages or ghosts the panel | A short panel life | A refresh policy with an interval floor, a deep sleep after every draw, and measured limits in P5. The interval is `unverified` until the LAFVIN document is read |
| BUSY never goes low | The firmware hangs | `wait_until` has a 5-second timeout and the loop retries on the next tick |
| A button node above 3.3 V | Damage to an S3 pin | U6 measures first, and B8 stops without it |
| The tap needs a common ground | Joins two battery systems | The tap is optional, and the default has no shared ground |
| A second Bluetooth adapter takes the wrong device | The IoT seed is exposed | The script binds the UB500 by USB id, pairs one MAC, and closes the window on exit |
| The XIAO's battery is small and Wi-Fi stays listening | Hours of runtime, not days | Modem sleep, a deep-slept panel, and a measurement in P5. USB-C power is the fallback |
| A2DP latency on video | Audio lags the picture | Out of scope. This is a desk music unit |
| Strapping pins on the S3 (GPIO0, 3, 45, 46) | A boot fault from a wire | None of them is used |
| The main task stack is too small for Wi-Fi, a 5 kB frame, and `serde_json` | A stack overflow reset that looks like a random crash | `sdkconfig.defaults` sets 8192 instead of the 3584 default, and B7 reports the measured high-water marks |
| A button wired to D6 (GPIO43, UART0 TX) | The ROM boot banner is driven onto the receiver's button node on every reset | The optional tap uses D0, D9, and D7. D6 is never a button |
| One track on screen for days | Fading from a panel that is never fully refreshed | `max_full_age_ms`: one Full a day, even when nothing changes |
| A secret printed in a log | A leaked Wi-Fi password or token | The build scan, no logging of headers or bodies, and `init` that prints neither |

## Open questions

1. What is the player on this host, and does it export MPRIS? Without a player that does, the bridge has nothing to show. `playerctl` is not installed, and the bridge does not need it. (Asked in U5 step 5, answered by C3's `once`.)
2. Does the LAFVIN documentation say how often it must be refreshed, and how often it must not? The starting `min_full_interval_ms` of 180 seconds and a refresh at least once a day are the Waveshare-family advice, and `unverified` for this module.
3. What size of cell, if any, runs the XIAO? (U7.)
4. Should the unit show anything when the receiver is off (`BT --`) beyond the status bar? v1 says no.
5. Does the user want volume on the screen? The field is reserved. Reading it means choosing the receiver's PipeWire node, which this plan avoids.
6. Is a second unit expected? Hostname, token, and address are per device in the plan, but `config.json` holds one.
7. When the tallow panel exists for this, is it a second sender to the same `POST /v1/status`, or does it replace the bridge? The contract allows either. Nothing is decided.
