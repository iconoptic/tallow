# Slicing for the Ender 3 on Klipper

Slicing is centralized on rustlan. You do not set up a slicer on any other machine.

## Use it

Open the panel's **Slice** page (`/slice`, the Slice tile on the menu), drag an STL onto it, and wait a few seconds. The file is sliced with this repo's settings, checked, and (by default) put on the printer's file list. It never starts a print: open Mainsail and start it there. The page also lists earlier files, with Download and "Put on the printer" buttons.

From a terminal on rustlan:

```bash
tools/slice_stl.py part.stl            # slice and check; writes data/slicer/out/part.gcode
tools/slice_stl.py part.stl --send     # ... and put it on the printer's file list
tools/slice_stl.py file.gcode --upload # check an existing file, then put it on the printer
```

## What it does

- Engine: PrusaSlicer 2.9.6 run headless (`sudo dnf install prusa-slicer`; Fedora ships that version). The checks warn if another version is installed.
- Settings: one file, `printer/slicer/ender3-pla-0.2.ini`. Change settings there, not in a slicer on another machine. It started as the settings PrusaSlicer embedded in your `MY_FAV_PI_TOP_SNAP_R2a` file, with these changes for this printer: Klipper G-code flavor, machine limits not emitted (Klipper ignores `M201`/`M203`/`M205`), objects labelled for the adaptive mesh, start code `PRINT_START BED=... EXTRUDER=...`, end code `PRINT_END`, 0.2 mm layers and first layer (the old 0.12 mm first layer left no room for a bed that moves by tenths of a millimetre), 210/205 C nozzle, 60 C bed, 5 mm retraction at 35 mm/s, the fan off for the first 3 layers, and a 6 mm brim (added 2026-11-22 for a print that failed at about 1 h; the cause was not confirmed).
- Placement: centred on the bed, lifted onto it if partly below. One STL at a time.
- Checks after every slice (a file that fails is kept beside a `.problems.txt` and is never sent): it calls `PRINT_START` before the first layer and `PRINT_END`; no command Klipper ignores; first layer 0.2 mm; temperatures in the PLA range (bed 40 to 80, nozzle 180 to 230); every extrusion inside the 235 mm bed; height under 245 mm. Run against your old Marlin-start file, it fails all four of the faults that were wrong with it.
- PrusaSlicer's Klipper flavor also writes its own `M190`, `M104`, and `M109` around `PRINT_START`. That is harmless: `PRINT_START` takes over and waits again.
- Sending is an upload to Moonraker's file list (`print=false`). The panel never sends G-code or starts a print.

## To change what it makes

Edit `printer/slicer/ender3-pla-0.2.ini` (the keys are PrusaSlicer's own; `layer_height`, `temperature`, `retract_length`, `fill_density`, `brim_width`, and so on), then slice again. `python -m unittest tools/tests/test_slice_stl.py` slices a cube with it and fails if a check no longer passes. For another material or nozzle, copy the file to a new name; the tool takes one profile for now.

## Bed surface

Clean the glass with isopropyl alcohol or dish soap and water before every print, and touch it only at the edges. A thin even stroke of glue stick helps PLA on glass. Hairspray also works.

## First prints, in this order

1. `printer/ender3/first_layer_test.gcode`: a 40 x 40 mm single-layer patch. It should come out as one smooth, slightly squished sheet. If it does not, fix the Z height before anything taller ([device note](../../docs/devices/creality-ender3-v422.md#calibration)).
2. A 20 mm cube through the Slice page.
3. Only then real parts.

## Not done

- No orientation or support choices: it slices the model as it is, with no supports. A part that needs them has to be fixed in the model for now.
- One profile (PLA, 0.2 mm). No per-file overrides.
- The page does not show a preview of the toolpath.
