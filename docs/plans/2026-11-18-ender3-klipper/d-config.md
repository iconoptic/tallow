# D: printer.cfg, validated offline

## D1 Offline validation container

- **Tier:** Grok 4.7 `high`. **Pi:** none (the container clones Klipper itself, at `KLIPPER_COMMIT`).
- **Needs:** C1 (a `klipper.dict` and `KLIPPER_COMMIT`).
- **Files:** new `tools/klipper-validate.Dockerfile`, `tools/printer.sh` (`validate`), `tools/tests/test_printer_tool.py`.
- **Do:**
  - The Dockerfile builds `tallow-klipper-validate:<KLIPPER_COMMIT short>` with a pinned Debian base (by digest, as `tools/rust-host.Dockerfile` pins its base), `git`, `gcc`, `python3-venv`. It clones `https://github.com/Klipper3d/klipper` at exactly `KLIPPER_COMMIT`, makes a venv, installs `scripts/klippy-requirements.txt` from that checkout, and builds the C helper once (`python -c 'import sys; sys.path.insert(0,"klippy"); import chelper; chelper.get_ffi()'`).
  - `tools/printer.sh validate [cfg]` builds the image with `podman build` if missing, then runs rootless with `--network=none`. It mounts `printer/ender3/` read-only at `/cfg` and the newest `data/printer/fw/*/klipper.dict` read-only, and runs:

    ```bash
    printf 'G90\nM104 S0\nM140 S0\n' > /tmp/test.gcode
    python klippy/klippy.py /cfg/printer.cfg -i /tmp/test.gcode -o /tmp/test.serial -v -d /dict/klipper.dict
    ```

    Exit 0 only when klippy exits 0 and its output has no `Config error`, `Unknown`, or `Option` error line. It prints the klippy lines that matter.
  - In batch mode `[mcu] serial` is ignored, so the real by-id path is fine in the file.
  - Add `validate --stock` that validates the stock `config/printer-creality-ender3pro-2020.cfg` from the image. That proves the harness before any of our edits.
- **Done when:** `tools/printer.sh validate --stock` exits 0. A copy of the stock file with one option misspelt, in a temp dir (`validate <path>`), exits non-zero. The test covers argument handling without Podman (mock `podman` on `PATH`).
- **Stop if:** `podman build` needs network on every run (it should only on first build), or the base image cannot be pinned by digest. Report it.

**Done (2026-11-18).** Image `tallow-klipper-validate:77d5d942ed2f`, base `debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc`. `tools/printer.sh validate --stock` exits 0 and prints `ok printer-creality-ender3pro-2020.cfg`. A second run prints no build line. A temp copy of that stock file with the first `position_max` renamed to `position_maxx` exits 1 and prints `Config error` and `Option 'position_max' in section 'stepper_x' must be specified`. The unit test mocks `podman` on `PATH`. cffi and markupsafe from that commit's requirements build from source, so the image also installs `python3-dev`, `libffi-dev`, `libc6-dev`, `make`, and `ca-certificates`.

## D2 Write `printer.cfg` and `macros.cfg`

- **Tier:** **Sonnet 5.5.** Wrong offsets and mesh bounds send the probe off the bed or the nozzle into it, and batch mode cannot catch geometry. **Pi:** read (list `~/printer_data/config/` to see whether `mainsail.cfg` is there).
- **Needs:** D1, and these `MEASURED.md` rows filled: **Probe offset** (X and Y) and **Machine modifications** (`none`, or what changed). Nothing else blocks (2026-11-19 revision). `Z endstop switch`, `Marlin backup`, and `Cards` are not config inputs. **Bed screws** `TBD` means: put each screw at 31.5 mm in from the nearest bed edge, convert to probe coordinates, clamp to what the probe can reach, flag the numbers `approximate` in `ARITHMETIC.md`, and let E1 step 9 correct them. Never guess the probe offset.
- **Files:** new `printer/ender3/printer.cfg`, new `printer/ender3/macros.cfg`, new `printer/ender3/ARITHMETIC.md`, `docs/devices/creality-ender3-v422.md` (`## Config`).
- **Do:** Commit nothing. The user reviews the diff.
  1. Copy the stock `printer-creality-ender3pro-2020.cfg` from the validation image (at `KLIPPER_COMMIT`) to `printer/ender3/printer.cfg`, unedited. Validate. That is the baseline in the diff. If the file is missing at that commit, list `config/*creality*` and stop.
  2. Ender 3 and Ender 3 Pro share the board and the bed. Keep stock axis limits unless `MEASURED.md` says the machine is modified.
  3. Edits:
     - `[mcu]` `serial:` the `PRINTER_SERIAL` path. `restart_method: command`.
     - `[bltouch]` `sensor_pin: ^PB1`, `control_pin: PB0`, `x_offset`, `y_offset` from `MEASURED.md`, `z_offset: 0` with `# set by PROBE_CALIBRATE in E1`. Same pins for a CR Touch, and no touch-mode options.
     - `[stepper_z]` `endstop_pin: probe:z_virtual_endstop`, remove `position_endstop`, `position_min: -5`.
     - `[safe_z_home]` `home_xy_position` so that the **probe** is at bed centre, `z_hop: 10`, `z_hop_speed: 5`.
     - `[bed_mesh]` `probe_count: 5, 5`. `mesh_min` and `mesh_max` keep the probe at least 10 mm inside the bed and the nozzle inside the axis limits, given the offsets. Klipper's `mesh_min` and `mesh_max` are **probe** coordinates.
     - `[screws_tilt_adjust]` four screws, with positions that put the probe over each knob, and `screw_thread: CW-M4`. A position the axis limits cannot reach for the probe gets the nearest reachable point and a comment.
     - `[exclude_object]` (empty).
     - `[include mainsail.cfg]` if that file is on the Pi. Copy it into `printer/ender3/` so validation sees it. Otherwise add `[virtual_sdcard] path: ~/printer_data/gcodes`, `[pause_resume]`, and `[display_status]`, and say so.
     - `[display]` stays (decision S4).
     - `[extruder]` `rotation_distance` and every PID value stay stock, with `# TODO E1`.
     - `[include macros.cfg]`.
  4. `macros.cfg`:
     - `PRINT_START` with params `BED` and `EXTRUDER`: `M140 S{BED}`, `G28`, `M190 S{BED}`, `BED_MESH_CALIBRATE ADAPTIVE=1`, `M109 S{EXTRUDER}`, a purge line along the front-left edge inside the axis limits.
     - `PRINT_END`: retract 2 mm, lift Z by 10 mm clamped to `max_z`, park at X0 and Y at max, `TURN_OFF_HEATERS`, `M107`, `M84`.
     - Every number comes from `printer.cfg` through `printer.toolhead.axis_maximum` or a `variable_` at the top of the macro. No hidden constants.
  5. `ARITHMETIC.md`: the sums for the home position, the mesh bounds, the screw positions, the purge line, and the park position, each from the `MEASURED.md` values and the stock limits.
  6. `tools/printer.sh validate` until it exits 0.
- **Done when:** `validate` exits 0. `git diff --no-index` from the stock file to `printer.cfg` is in your report. Every changed value is either in the list above, in `MEASURED.md`, or in `ARITHMETIC.md`. The device note's `## Config` names the files and the open TODOs.
- **Stop if:** any value would have to be guessed. List it.

**Stopped (2026-11-18).** No `printer.cfg` or `macros.cfg` was written. These values would have to be guessed:

- Probe offset X and Y. `MEASURED.md` says TBD. They set `x_offset`, `y_offset`, `safe_z_home`, the mesh bounds, the screw positions, and the purge line.
- Whether the bed and motion are unmodified. Hotend, extruder, and bed size are not stated. Stock axis limits are right only when the bed and motion are unmodified.
- `PRINTER_SERIAL` was empty at the stop. Later the same evening `status` recorded `/dev/serial/by-id/usb-1a86_USB_Serial-if00-port0`.

The machine (Ender 3, not an Ender 3 Pro), the probe (genuine CR Touch on the 5-pin header), the network (`192.168.86.50`), and the slicer (it runs on rustlan) are in `MEASURED.md`. The rows still TBD are the Z endstop switch, the probe offset, the bed screws, the Marlin backup, and the cards. The data cable is the Pi's CH340, `usb-1a86_USB_Serial-if00-port0`. Bed screws may use the stock Ender 3 positions and be flagged; that row is not the stop.

The Pi config directory was listed and not written. `mainsail.cfg` is a symlink to `/home/btgrant/mainsail-config/mainsail.cfg`. There is no `printer.cfg` and no `macros.cfg`. `moonraker.conf` was left alone.


**Done, provisional (2026-11-20).** The 2026-11-18 stop stands as written. The user then gave X (caliper, 44.3 mm, left of the nozzle) and said the machine is modified only with springs, knobs, and a glass bed, so axis limits stay stock. Y is not measured, so `y_offset: 0` is a placeholder, with mesh margins that cover about 8 mm of error and an E1 step to measure it by jogging ([ARITHMETIC.md](../../../printer/ender3/ARITHMETIC.md)). `tools/printer.sh validate` exits 0. Checked in Klipper's source: `safe_z_home` and `screws_tilt_adjust` take nozzle positions, and `bed_mesh` takes probe positions. The probe cannot reach x > 190.7, so the two right-hand screws are clamped. On 2026-12-01 a caliper remeasure after a nozzle swap set X to 47.5 mm, and the reach is 187.5 ([Config](../../devices/creality-ender3-v422.md#config)). `mainsail.cfg` is the Pi's `client.cfg` copied into the repo for validation, so a push replaces the Pi's symlink with a regular file. No push was run.

## D3 Push and pull with a drift check

- **Tier:** Grok 4.7 `xhigh`. **Pi:** read (to test `pull`; `push` is the user's).
- **Needs:** D1.
- **Files:** `tools/printer.sh` (`push`, `pull`), `tools/tests/test_printer_tool.py`, `printer/ender3/README.md`.
- **Why:** `SAVE_CONFIG` rewrites `printer.cfg` on the Pi and appends a `#*# <---------------------- SAVE_CONFIG ---------------------->` block. The repo copy and the Pi copy must never silently overwrite each other.
- **Do:**
  - The managed files are `printer.cfg`, `macros.cfg`, and `mainsail.cfg` if present. Nothing else on the Pi is touched, `moonraker.conf` included.
  - `pull` copies them over SSH into `data/printer/pulled/<timestamp>/`, then into `printer/ender3/`, and records the SHA-256 of each in `printer/ender3/.synced` (committed). It refuses when a repo file has uncommitted changes, or differs from `.synced`, unless `--force`.
  - `push`:
    1. Runs `validate` first, and stops on failure.
    2. Queries `GET /printer/objects/query?print_stats` on the Pi (from `rustlan`, through `curl`) and refuses unless `print_stats.state` is `standby`, `complete`, `cancelled`, or `error`.
    3. Reads the Pi's current hashes and refuses if any differs from `.synced` (someone ran `SAVE_CONFIG` and nobody pulled). It prints `run tools/printer.sh pull first`.
    4. Copies with `scp` to a temp name and moves into place on the Pi (one `mv` per file), then updates `.synced`.
    5. Does not restart anything. It prints: `In Mainsail, run FIRMWARE_RESTART when idle.`
  - `push` and `pull` both print what they would do with `--dry-run`.
- **Test:** with a fake `ssh`, `scp`, and `curl` on `PATH` that act on a temp "Pi" directory, cover: a pull, then a push with no drift, succeeds; a SAVE_CONFIG-style edit on the fake Pi makes `push` refuse; `print_stats.state=printing` makes `push` refuse; a failed `validate` makes `push` refuse; `pull` refuses over an uncommitted repo edit.
- **Done when:** the tests pass in `tools/mesh.sh check --fast`. A real `tools/printer.sh pull --dry-run` against the Pi lists the files. Do not run a real `push`.

**Done (2026-11-18).** No real `push` was run. `tools/printer.sh pull --dry-run` printed `mainsail.cfg` and wrote nothing (the Pi has no `printer.cfg` or `macros.cfg`). The unit tests cover a pull then a push with no drift, a SAVE_CONFIG-style Pi edit, `print_stats.state=printing`, a failed validate, an uncommitted repo file, and a symlinked `mainsail.cfg` stored as a regular file. `pull` follows that symlink because the Pi's `mainsail.cfg` is one. `tools/mesh.sh check --fast` still stops in `cargo fmt --check` on the untracked `firmware/cam/src/station.rs`, which this task does not own. The printer unit tests inside that check pass (`Ran 15 tests`, `OK`).
