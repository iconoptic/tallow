# C: Host and status API

Everything on this host that the desk unit needs: the receiver pairs as an audio sink, and a small bridge pushes now-playing JSON to the unit ([contract.md](contract.md)).

## Audio path

```text
 receiver ◀── A2DP ── PipeWire sink (bluez_output.<MAC>) ◀── any player
 receiver ── AVRCP ──▶ BlueZ ──▶ uinput key events (play, pause, next, previous)
```

- BlueZ and PipeWire (`wpctl`) are installed here. `playerctl` is not.
- The audio adapter is the TP-Link UB500 (`2357:0604`), bound by USB id, never the Realtek combo (D8). HCI numbers move, so the script finds the adapter by its USB id the way [`tools/setup_iot_ble.sh`](../../../tools/setup_iot_ble.sh) does.
- Pairing is for **one named MAC**. The adapter is pairable only inside the `pair` command's window, and the script turns it off again on exit, including on error.
- The AVRCP buttons arrive as key events from a uinput device that BlueZ creates. Whether anything acts on them depends on the session ([C5](#c5-check-the-button-path)).

## Status path

`tools/desk_status.py` reads three things and sends one JSON snapshot ([contract.md](contract.md)):

| Field | Source |
| --- | --- |
| `link` | BlueZ `org.bluez.Device1.Connected` on the receiver's MAC. `pairing` while the pair window is open, `unknown` if BlueZ cannot be read |
| `playback`, `title`, `artist`, `album`, `position_s`, `duration_s` | MPRIS on the **session bus**: the player that is `Playing`, else the most recently seen one. A player whose bus name starts with `org.mpris.MediaPlayer2.bluez` is the receiver's own remote and is ignored |
| `volume_pct` | Not read in v1. Always null |

Because it needs the session bus, the bridge runs as the logged-in user, as a **user service**, not as root.

Config: `data/desk/config.json`, mode `0600`, keys `device` (an address on `10.87.0.0/24`), `port` (8090), `token`, `receiver_mac`. The file is gitignored under `data/` and no agent reads it.

---

## C1 The audio setup script

- **Tier:** Grok 4.7 `med`.
- **Read:** `tools/setup_iot_ble.sh` (all of it; it is the house style and has the by-USB-id adapter lookup), `.cursor/rules/host-config-scripts.mdc`.
- **Files:** new `tools/setup_desk_audio.sh`, new `tools/tests/test_setup_desk_audio.py`, `docs/devices/epaper-bt-node.md` (`## Audio path`).
- **Do:** A `bash` script with `set -euo pipefail`, idempotent, with a usage comment and `--help`. It never rfkills anything, never touches the Realtek combo, and never edits `secrets/iot-ble/accept_macs`. Subcommands:
  - `status`: print the adapter found by USB id (`2357:0604`) or say it is missing, whether it is powered, whether it is pairable, the paired devices on it, and the receiver's connection state if a MAC is configured. Read-only. Needs no `sudo`.
  - `pair <MAC>`: refuse a MAC that is not six colon-separated hex bytes. Refuse if the adapter is missing. Power the UB500 on and make it pairable for at most 60 seconds. Run `scan on` only until that one MAC appears or the time ends, then `pair`, `trust`, and `connect` that MAC and no other. Turn pairable off on every exit path (`trap`). Then print `wpctl status` lines that mention the sink, and the MAC and sink name.
  - `forget <MAC>`: `remove` that MAC from the UB500 only, and turn pairable off.
  - `--adapter <hciN>` overrides the lookup for the `status` command only.
  It uses `bluetoothctl` with `--controller <address>` (or `select`) so it cannot act on the combo by mistake. It must be possible to run its parsing and argument checks without any Bluetooth hardware: put the pure parts behind a `--dry-run` that prints the `bluetoothctl` commands it would send and sends none.
- **Done when:** `bash -n tools/setup_desk_audio.sh` passes, and so does `shellcheck` if it is installed (say if it is not). `tools/tests/test_setup_desk_audio.py` runs the script with `--dry-run` and checks: a bad MAC is refused; `pair` names exactly one MAC and never `scan on` without a stop; `pair` always ends with pairable off in the printed plan; the combo's USB id `0bda:d723` appears nowhere in a command the script would send; `forget` names one MAC. The test is added to the Python test list in `run_check` (`grep -n 'test_.*\.py' tools/mesh.sh` shows where). `tools/mesh.sh check --fast` passes. **The script is not run for real.** The user runs it in [U3](user-actions.md#u3-confirm-the-audio-adapter) and [U5](user-actions.md#u5-pair-and-listen).
- **Stop if:** the UB500 cannot be told apart from the combo by USB id in `/sys`, so the script could act on the wrong adapter.

**Code done (2026-11-30), not run on hardware.** `bash -n tools/setup_desk_audio.sh` passed. `shellcheck` is not installed. The dry-run tests passed. On this host USB `2357:0604` and USB `0bda:d723` are different controllers, so the stop did not fire. `bluetoothctl` 5.87 has `select` and no `--controller`; the script uses `select`. The script was not run to pair.

## C2 Bridge core

- **Tier:** Grok 4.7 `med`.
- **Read:** [contract.md](contract.md), and the head of `tools/klipsch_ble.py` plus `tools/tests/test_klipsch_ble.py` for the repo's Python test style (about 60 lines each).
- **Files:** new `tools/desk_status.py` (the pure part only), new `tools/tests/test_desk_status.py`.
- **Do:** Standard library only, no D-Bus yet. Pure functions:
  - `ascii_clean(text: str, limit: int = 96) -> str`: Unicode NFKD, drop combining marks, replace what is still outside `0x20`–`0x7E` with `?`, collapse runs of whitespace, cut at `limit` bytes.
  - `build_status(seq, link, player) -> dict`: `player` is a plain dict of what MPRIS gave (`status`, `title`, `artist` as a string or a list, `album`, `position_us`, `length_us`), or `None`. It returns exactly the contract's fields. Microseconds become whole seconds. A missing or negative value is `None`. An `artist` list is joined with `, `. `volume_pct` is `None`.
  - `choose_player(players: list[dict]) -> dict | None`: the first `Playing`, else the first `Paused`, else the most recently seen, ignoring any whose name starts with `org.mpris.MediaPlayer2.bluez`.
  - `changed(prev, new) -> bool`: true when anything but `seq` and `position_s` differs, or when `position_s` moved by more than 5 seconds from where `prev` plus the elapsed time predicts. The caller passes the elapsed seconds.
  - `encode(status) -> bytes`: compact JSON, and it raises if the result is over 1,000 bytes, to stay under the contract's 1,024.
- **Done when:** `.venv/bin/python -m unittest tools/tests/test_desk_status.py` passes and the file is in `run_check`'s Python list, so `tools/mesh.sh check --fast` passes. Tests named as sentences cover: accents (`Beyoncé` becomes `Beyonce`); CJK and emoji become `?`; a 400-byte title is cut to 96; an artist list; a missing length; a negative position; `choose_player` prefers playing over paused and ignores the bluez remote; `changed` ignores `seq` and ignores position creep that matches the prediction; `encode` of 96-byte fields is under 1,024 bytes.
- **Stop if:** the contract and the sizes cannot both hold.

**Done (2026-11-30).** `.venv/bin/python -m unittest tools/tests/test_desk_status.py` passed. A 96-byte title, artist, and album encode under 1,024 bytes. The stop did not fire.

## C3 Bridge I/O

- **Tier:** Grok 4.7 `high`.
- **Needs:** C2.
- **Read:** `tools/desk_status.py` and its test, [contract.md](contract.md), and the `dbus_fast` usage in `tools/klipsch_ble.py` or `tools/ble_discover.py` if either imports it (`grep -n dbus tools/*.py`); otherwise the `dbus_fast.aio.MessageBus` docs in `.venv/lib/*/site-packages/dbus_fast/`.
- **Files:** `tools/desk_status.py`, `tools/tests/test_desk_status.py`, `docs/devices/epaper-bt-node.md` (`## Status path`).
- **Do:**
  - Subcommands: `init --device <addr> --mac <receiver MAC>`, `once`, and `run`.
  - `init` writes `data/desk/config.json` (mode `0600`, directory `0700`) with a fresh `secrets.token_hex(16)`, and writes `desk_token: <the same value>` into `firmware/desk/secrets.yaml` (mode `0600`) by replacing an existing `desk_token` line or appending one, keeping every other line. It prints neither. It refuses an address outside `10.87.0.0/24` and refuses to overwrite an existing config unless `--force`.
  - `once` reads BlueZ and MPRIS once, prints the JSON it would send (never the token), and exits. It sends nothing.
  - `run` loops. It reads the receiver's `Connected` and the MPRIS players over `dbus-fast`, subscribing to `PropertiesChanged` on both and also polling every 2 seconds. It POSTs when `changed` is true and at least every 15 seconds. It follows the contract's host rules: 3-second timeout, back-off 1, 2, 4, 8, 15 seconds, stop on 401 and say so once, log every non-200 with its code. It waits for `GET /v1/health` to answer after a refusal before it resumes. It never logs the token or the request headers.
  - Sending uses `http.client` from the standard library.
  - Reading MPRIS and BlueZ is isolated in two small classes with a fake each for tests. The real D-Bus classes get no unit test, and the report must say so.
- **Done when:** `tools/mesh.sh check --fast` passes. Tests use a local `http.server` on `127.0.0.1` as the device and cover: a push on change and none when nothing changed; a heartbeat at 15 s with a fake clock; a `401` stops pushing and logs once; a refused connection backs off 1, 2, 4, 8, 15, 15; a `400` is logged and does not stop the loop; the token is in no log line and not in `once` output (grep the captured output for it); `init` writes both files with mode `0600`, keeps the other lines of an existing `secrets.yaml`, refuses `192.168.1.5`, and refuses a second run without `--force`. `.venv/bin/python tools/desk_status.py once --help` exits 0. **Not run against a device or a real bus.**
- **Stop if:** `dbus-fast` is not importable in `.venv`. Report; do not add a dependency.

**Code done (2026-11-30), not run on a device or a real bus.** `dbus-fast` imports from `.venv`. The push-loop tests passed, including `once --help`. `BluezLink` and `MprisPlayers` have no unit test. The stop did not fire.

## C4 Install the bridge as a user service

- **Tier:** Grok 4.7 `low`.
- **Needs:** C3.
- **Read:** `tools/tallow-panel.service` (the shape of a unit here), `tools/deploy_panel.sh` (the header comment and how it installs; do not read the rest), `.cursor/rules/host-config-scripts.mdc`.
- **Files:** new `tools/tallow-desk-bridge.service`, new `tools/install_desk_bridge.sh`, `docs/devices/epaper-bt-node.md`.
- **Do:** A **user** unit (`~/.config/systemd/user/`) that runs `tools/desk_status.py run` from `~/Projects/tallow` with `Restart=on-failure`, `RestartSec=5`, `After=bluetooth.target`, and no secret on its command line or in `Environment=`. `install_desk_bridge.sh` copies the unit, runs `systemctl --user daemon-reload` and `enable --now`, supports `--dry-run`, `status`, and `remove`, refuses to run as root, and is idempotent. It does **not** edit `firmware/desk/secrets.yaml` or the AP. Put the user's AP steps in the device note as commands to copy ([U4](user-actions.md#u4-network-and-token) is the source).
- **Done when:** `bash -n` passes on the script, `systemd-analyze verify tools/tallow-desk-bridge.service` has no error (or say it could not run), and `--dry-run` prints every command it would run and runs none. Add the dry-run to a test in `tools/tests/test_setup_desk_audio.py` or a new test file in the Python list. **The script is not run for real.**
- **Stop if:** a user unit cannot reach the session bus. Report what you checked.

**Code done (2026-11-30), not run.** `bash -n tools/install_desk_bridge.sh` passed. `systemd-analyze verify tools/tallow-desk-bridge.service` exited 0 with no output. `--dry-run` prints the install commands and runs none. `systemctl --user show-environment` includes `DBUS_SESSION_BUS_ADDRESS` (`unix:path=/run/user/1000/bus`), so this login's user services can see the session bus. The script was not run for real. The stop did not fire.

## C5 Check the button path

- **Tier:** Grok 4.7 `high`.
- **Needs:** C1, and [U5](user-actions.md#u5-pair-and-listen) pasted into the device note: the receiver is paired, and the user ran `evtest` (or `libinput debug-events`) while pressing each button and pasted the key names.
- **Read:** the U5 output in `docs/devices/epaper-bt-node.md`, `tools/desk_status.py` (`grep -n '^def \|^class '`).
- **Files:** `docs/devices/epaper-bt-node.md`, and only if needed new `tools/desk_buttons.py` with `tools/tests/test_desk_buttons.py`.
- **Do:**
  - If the note says a desktop session already maps those keys to the player (pressing play paused the music), write that in the note and **stop with no code**.
  - If key events appear and nothing acts on them, write `tools/desk_buttons.py`: read the BlueZ AVRCP uinput device with `evdev` **only if it is already importable in `.venv`**, otherwise read `/dev/input/event*` by the device name the user pasted, using the standard library, and call MPRIS `PlayPause`, `Next`, and `Previous` on the player `choose_player` picks. Map only `KEY_PLAYPAUSE`, `KEY_PLAYCD`, `KEY_PAUSECD`, `KEY_NEXTSONG`, and `KEY_PREVIOUSSONG`. Ignore every other key and every other input device. Reading `/dev/input` needs a group the user is already in: say which, and do not change groups.
  - If no key events appear at all, the receiver is not sending AVRCP. Write that in the note with the pasted output, and stop. The buttons then work only through the receiver's own firmware.
- **Done when:** the note records which of the three cases it is, with the user's pasted output. If code was written, its tests cover the key mapping, an unmapped key being ignored, and a missing player. `tools/mesh.sh check --fast` passes.
- **Stop if:** the user's paste is missing. Do not guess the case.

**Blocked (2026-11-30).** [U5](user-actions.md#u5-pair-and-listen) is not in the device note. The receiver is not paired, and there is no `evtest` or `libinput` paste. No button handler was written.
