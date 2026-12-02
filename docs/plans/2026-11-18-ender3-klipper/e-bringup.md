# E: Bring-up and calibration (live, with the user)

## E1 Bring-up and calibration guide

- **Tier:** **Sonnet 5.5**, or Grok 4.7 `xhigh` if the user wants it and it follows [the tripwires](#e1-tripwires) with no improvising. This is live. The agent reads results the user pastes, and decides whether to go on. **Pi:** read (`~/printer_data/logs/klippy.log`, and `tools/printer.sh status` and `pull`).
- **Needs:** D2, D3, the user's [U4](user-actions.md#u4-flash-the-board-once-by-sd-card) and [U5](user-actions.md#u5-stop-the-5-v-backfeed), and the config pushed by the user (`tools/printer.sh push`).
- **Files:** `docs/devices/creality-ender3-v422.md` (`## Calibration`), `printer/ender3/` through `pull`, `printer/ender3/MEASURED.md`.

Prompt:

> Read `docs/plans/2026-11-18-ender3-klipper/README.md` ("Rules for this run") and this task. You do not send commands. Give the user one step at a time, say what a correct result looks like, and read what they paste back. Stop on any surprise. You may read `klippy.log` on the Pi over SSH.

Order. Do not skip, and stop on any surprise:

1. `FIRMWARE_RESTART`. Expect `ready`. If `mcu: Unable to connect`: check the data cable, check `[mcu] serial` against `ls /dev/serial/by-id/` (from `tools/printer.sh status`), then suspect the flash: ask for C1 again (a new file name), and the user reformats the card (U3, U4). Read `klippy.log` for the cause.
2. Check the 5 V backfeed fix: with the PSU off and USB in, Klipper should show the MCU as lost.
3. `QUERY_ENDSTOPS` with nothing pressed, then holding X, then Y. Expect `open` / `TRIGGERED` to match.
4. `BLTOUCH_DEBUG COMMAND=pin_down`, `pin_up`, then `QUERY_PROBE` (expect `open`). Touch the pin during `QUERY_PROBE`: expect `TRIGGERED`. If it reads backwards, the `^` or `!` on `sensor_pin` is wrong. Fix it in `printer/ender3/printer.cfg`, `validate`, and the user pushes. Do not guess further. **No Z homing until this passes.**
5. `STEPPER_BUZZ STEPPER=stepper_x`, then `y`, `z`, `extruder`. Each should move toward + first. A wrong one gets `!` on its `dir_pin`, through the repo, validate, and push.
6. `G28 X Y`, then `G28`. The user keeps a hand on the power switch.
7. `PID_CALIBRATE HEATER=extruder TARGET=210`, `SAVE_CONFIG`. Then `HEATER=heater_bed TARGET=60`, `SAVE_CONFIG`. After each one: the user runs `tools/printer.sh pull`.
8. `PROBE_CALIBRATE` (paper test, `TESTZ`, `ACCEPT`), `SAVE_CONFIG`, pull. Then `PROBE_ACCURACY`: range under 0.025 mm.
9. `SCREWS_TILT_CALCULATE`. The user turns knobs, and repeats until all are within about `00:05`.
10. Extruder: mark 120 mm of filament, heat to 210, `G91`, `G1 E100 F100`, measure. New `rotation_distance` = old × (actual / 100). Put it in the repo's `printer.cfg`, validate, and the user pushes.
11. After E2: a 20 mm cube from a slicer upload. During the first layer, use Mainsail's Z offset buttons. Afterwards `Z_OFFSET_APPLY_PROBE`, `SAVE_CONFIG`, pull.

After each step, add one dated line to the device note's `## Calibration` with the measured value (PID numbers, z_offset, probe range, rotation distance).

- **Done when:** the cube printed from a slicer upload, with no SD card and no LCD use. The repo `printer.cfg` matches the Pi (`tools/printer.sh pull` reports no change).

## E2 Slicer profile

- **Tier:** Grok 4.7 `low`. **Pi:** none.
- **Needs:** E1 step 7.
- **Files:** new `printer/ender3/slicer.md`.
- **Do:** write the steps for the user's slicer (ask which: OrcaSlicer or PrusaSlicer), with no guessing of placeholder names. For OrcaSlicer: physical printer, host type **Klipper (via Moonraker)**, URL `http://<PRINTER_ADDR>`; start G-code `PRINT_START BED=[bed_temperature_initial_layer_single] EXTRUDER=[nozzle_temperature_initial_layer]`. For PrusaSlicer: host type **OctoPrint**, same URL; start G-code `PRINT_START BED=[first_layer_bed_temperature] EXTRUDER=[first_layer_temperature]`. Check each placeholder against that slicer's own placeholder list, and say if one differs in the user's version. End G-code `PRINT_END`. Turn on **Label objects** (needed by `exclude_object` and the adaptive mesh). Turn off the slicer's own heat and wait lines (`M190`, `M109` before the start G-code), because `PRINT_START` waits.
- Upload works only from an address on the Pi's allowlist (B1).
- **Done when:** the file exists and names the slicer version it was checked against.

### E1 tripwires

For a Grok driver. If the user's paste matches a row, say that row's action and nothing else. If it matches none, **stop and tell the user to power off and bring in a Sonnet agent.**

| Paste shows | Action |
| --- | --- |
| `Unable to connect` / `mcu 'mcu': Unable to open serial port` | Cable and `[mcu] serial` path (`tools/printer.sh status`). Then `klippy.log` on the Pi. Then a rebuild with a new `.bin` name (C1) and U3 again |
| `Timer too close`, `Lost communication`, `Unable to read tmc` | Stop. Read `klippy.log`. Do not continue until the cause is known |
| `ADC out of range` or a heater temperature of -273 or 0 | **Power off.** Thermistor wiring. No heating |
| `Heater ... not heating at expected rate` | **Power off.** Stop. Do not raise `max_error` |
| `Move out of range` on a home or a probe move | Stop. A probe-offset or mesh-bound error in the config. Hand to Sonnet |
| Probe reads `TRIGGERED` with the pin up and untouched, or `open` when touched | Step 4 failure. Do not home Z. Fix the `^`/`!` on `sensor_pin` |
| Any axis moves the wrong way in `STEPPER_BUZZ` | Flip that `dir_pin` with `!`. Never flip the Z direction after a home attempt without re-checking steps 5 and 6 |
| Nozzle touches the bed before the probe triggers | **Power off.** Stop. Hand to Sonnet |
| `PROBE_ACCURACY` range over 0.025 mm | Re-seat the probe and the bed clips. Do not continue to the mesh |
