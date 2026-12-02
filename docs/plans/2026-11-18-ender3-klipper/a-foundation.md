# A: Foundation

## A0 Record the satellite host class

- **Tier:** Grok 4.7 `med`. **Pi:** none.
- **Files:** `.cursor/rules/iot-network-isolation.mdc`, `docs/04-firmware-liberation-and-network-isolation.md`.
- **Why:** The rule says every Wi-Fi IoT device lives on `tallow-iot` and the panel is the only path in. S1 puts the printer Pi on the house LAN. Without a written class, the next agent will either "fix" the Pi into the sandbox or read the exception as a general one.
- **Do:**
  - In the rule, add a short section **Satellite hosts** after "How people reach devices". A satellite host runs open software the user builds (the only one is the printer Pi, `tallow-printer`), opens no vendor cloud connection, and sits on the house LAN. Its own firewall admits only `rustlan` and named workstations. It never joins `tallow-iot`, and `tallow-iot` never gets a route to it. Add one BAD/GOOD line pair: BAD is a vendor-firmware device on the LAN called a satellite; GOOD is the printer Pi.
  - In docs/04, add `## Satellite hosts` after `## Host access point`, with the same facts, a pointer to [the plan](../2026-11-18-ender3-klipper/README.md), and the sentence: "MainsailOS's default `trusted_clients` includes `10.0.0.0/8`; the printer uses exact addresses ([b-pi-host.md](../2026-11-18-ender3-klipper/b-pi-host.md))."
  - Write the paths as relative links from each file's own location. The two lines above are written from this plan's directory.
- **Done when:** both files have the section, and `grep -n 'Satellite' .cursor/rules/iot-network-isolation.mdc docs/04-firmware-liberation-and-network-isolation.md` shows both. No other line in either file changed (`git diff --stat`).
- **Stop if:** the rule's front matter would need to change.

**Done (2026-11-18).** `grep -n Satellite` shows the rule at line 48 and docs/04 at line 130. The rule diff is only the new section. docs/04 already had two reservation-row edits in the working tree; this task only added the section. Front matter was not touched.

## A1 Device note and repo map

- **Tier:** Grok 4.7 `low`. **Pi:** none.
- **Files:** new `docs/devices/creality-ender3-v422.md`, `AGENTS.md` (the "Where to look" table, and the "Next work" row), `README.md` (the catalog, if it lists devices).
- **Do:**
  - Create the device note, with these headings and short facts from [README.md](README.md) only: `## This unit` (V4.2.2, GD32F303, CH340 on USART1 PA10/PA9, stock LCD kept; machine and probe go in `MEASURED.md`), `## Host` (Pi 4, MainsailOS, `tallow-printer`, LAN satellite), `## Firmware build` (empty, C1 fills it), `## Config` (empty, D2 fills it), `## Calibration` (empty, E1 fills it), `## Panel` (empty, F2 fills it). Mark empty sections "Not done yet."
  - Add one `AGENTS.md` table row: "3D printer (Ender 3, Klipper)" → `docs/devices/creality-ender3-v422.md`, `docs/plans/2026-11-18-ender3-klipper/README.md`, `printer/ender3/`, `tools/printer.sh`. Edit `AGENTS.md`, not `CLAUDE.md` (a link to it).
  - In the "Out of scope unless user asks" list, nothing changes. In the Mission paragraph, add one sentence: "The user added one 3D printer (Klipper, a LAN satellite host) on 2026-11-18."
- **Done when:** the note exists. `git diff --stat` shows only these files, and `readlink CLAUDE.md` still prints `AGENTS.md`.

**Done (2026-11-18).** `docs/devices/creality-ender3-v422.md` exists. `readlink CLAUDE.md` prints `AGENTS.md`. The working tree already had other edits, so `git diff --stat` is not limited to these files. Machine and probe are in [This unit](../../devices/creality-ender3-v422.md#this-unit).

## A2 `printer/ender3/` and `tools/printer.sh` skeleton

- **Tier:** Grok 4.7 `med`. **Pi:** none.
- **Files:** new `printer/ender3/host.env`, `printer/ender3/MEASURED.md`, `printer/ender3/README.md`, new `tools/printer.sh`, `.gitignore`, new `tools/tests/test_printer_tool.py`, `tools/mesh.sh` (add the test to `check --fast` the way `test_mesh_tool.py` is run).
- **Do:**
  - `host.env`: shell `KEY=value` lines, committed. `PRINTER_HOST=tallow-printer`, `PRINTER_SSH_USER=`, `PRINTER_ADDR=`, `PRINTER_SERIAL=` (the `/dev/serial/by-id` path), `KLIPPER_COMMIT=`. Empty values are filled by later tasks or by the user. No secrets go in this file.
  - `MEASURED.md`: a table with one row per U0 item, columns `Item | Value | Measured on`. MCU is filled: `GD32F303 | 2026-11-18`. The other rows start empty. Later fills are in the result below.
  - `README.md`: three lines on what the directory is, and that `printer.cfg` here is the source of truth.
  - `.gitignore`: add `data/printer/` (firmware builds, pulled snapshots, the container cache).
  - `tools/printer.sh`: `bash`, `set -euo pipefail`, a usage header that is the source of truth (as in `tools/mesh.sh`). Subcommands `validate`, `push`, `pull`, `status`, `fw-fetch`, each printing `not built yet (task <ID>)` and exiting 2, except `--help`. It sources `printer/ender3/host.env` and refuses (exit 2, clear message) when a value a subcommand needs is empty.
  - The test runs `tools/printer.sh --help` (exit 0, every subcommand named) and `tools/printer.sh status` with an empty `PRINTER_ADDR` (exit 2, a message naming `PRINTER_ADDR`). It uses a temp copy of `host.env` through a `PRINTER_ENV` override variable, never the real one.
- **Done when:** `tools/mesh.sh check --fast` passes, and its output shows the new test ran.

**Not done (2026-11-18).** The skeleton, `host.env`, `MEASURED.md`, the README, `.gitignore`, and `tools/tests/test_printer_tool.py` are in place. `.venv/bin/python -m unittest -v tools.tests.test_printer_tool` prints `Ran 2 tests` and `OK`. With an empty `PRINTER_ADDR`, `tools/printer.sh status` exits 2 and names `PRINTER_ADDR`. `tools/mesh.sh check --fast` runs that test (the host-tool unittest exits 0) and then stops in `cargo fmt --check` on `firmware/cam/src/station.rs` and `firmware/cam-hal/src/lib.rs`, which this task does not own. B2 later filled the address and `status` exits 0 ([b-pi-host.md](b-pi-host.md)). C1 built `fw-fetch` ([c-firmware.md](c-firmware.md)). D1 built `validate` and D3 built `push` and `pull` ([d-config.md](d-config.md)). D2 did not write `printer.cfg`. Machine, probe, network, and slicer are filled in [MEASURED.md](../../../printer/ender3/MEASURED.md). The rows still open are named in [Config](../../devices/creality-ender3-v422.md#config).
