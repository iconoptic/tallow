# Tonight: the one-go sheet

Written for a tired person. Do the boxes in order. Then hand the agent the prompt at the bottom.

Done already (2026-11-18): Pi imaged, hardened, reachable at `192.168.86.50`. Firmware built: `data/printer/fw/ender3-20261118-1908/ender3-20261118-1908.bin` (38 KB, GD32 setting on). Offline validation works. Push and pull work. Nothing has touched the printer yet.

## 1. At the printer, with a ruler (5 minutes)

- [ ] **Probe offset.** Measure from the **nozzle tip** to the **CR Touch pin**, in mm, looking down on the bed.
  - X: probe left of nozzle is **negative**, right is positive. (Ender 3 CR Touch mounts are usually about −40 to −48.)
  - Y: probe in front of the nozzle is **negative**, behind is positive. (Usually about −5 to +5.)
  - Write both as `X=…, Y=…`. Half a millimetre is fine.
- [ ] **Stock machine?** Say `none` if bed, hotend, extruder, and motion are all stock. Otherwise say what changed (a glass bed, a direct drive, a bigger bed…).
- Everything else is optional tonight: Z endstop switch (leave it plugged in), Marlin photos, bed screw positions (stock is assumed and E1 fixes it).

Put the two answers in `printer/ender3/MEASURED.md`, or just paste them to the agent.

## 2. On archelo, one command to make the flash card

The sacrificial 32 GB card is in archelo (`btgrant@192.168.86.48`) as `/dev/sda`. It was checked 2026-11-19: 28.9 GB, removable, USB, unmounted, an old Pi image on it, and the system disk is the NVMe. The script and the firmware are already staged in `~/printer-flash/` there (SHA-256 `45bc0e3a…489f5b` matches `rustlan`).

```bash
ssh -t btgrant@192.168.86.48
lsblk -o NAME,SIZE,RM,TRAN,MODEL      # sda should still be 28.9G, RM 1, usb. If not, stop
cd ~/printer-flash
sudo ./printer_flashcard.sh /dev/sda ender3-20261118-1908.bin   # type: sda
```

It prints the card's files at the end: exactly one, `ender3-20261118-1908.bin`. Then `sudo eject /dev/sda` and take the card out. If the script ever shows a different disk, answer anything but `sda` and it stops.

The Ender 3 V4.2.2 board has a **microSD slot on the board itself**, so the card goes straight in, with no adapter.

## 3. At the printer, flash once

1. Printer **off**. Pull the Pi's USB cable out of the printer. Card **in**.
2. Printer **on**. Wait a full 60 seconds. The LCD stays **blank**: that is correct.
3. Printer **off**. Card **out**.

## 4. Stop the 5 V backfeed

- [ ] Put Kapton or electrical tape over the **outermost pin (pin 1, 5 V)** of the cable's USB-A plug, or use a "USB data-only" adapter. Plug it back into the printer and the Pi.
- Check: with the printer's PSU **off**, the LCD stays dark.

## 5. Power on, then hand over

Printer on, with a hand near the power switch. Mount the printer cam later: it is not needed for bring-up.

## What the agents do next

| Order | Task | Who | You do |
| --- | --- | --- | --- |
| 1 | D2 write `printer.cfg` and `macros.cfg` | Sonnet 5.5 (once, offline, about 10 minutes) | Read the diff it reports |
| 2 | `tools/printer.sh push` | **you** | Run it. It refuses if the Pi was changed or a print is running |
| 3 | In Mainsail: `FIRMWARE_RESTART` | you | Open `http://192.168.86.50/` from rustlan. State should become `ready` |
| 4 | E1 live bring-up | Grok 4.7 `xhigh` with the tripwires, or Sonnet | Paste results, one step at a time |
| 5 | E2 slicer profile | Grok `low` | Say OrcaSlicer or PrusaSlicer |
| 6 | F1–F4 panel `/printer` page | Sonnet (F1), then Grok | Nothing. It needs no printer and can run any time |

Tasks 1 and 6 can run while you do steps 2 to 4 above.

## Prompts

D2 (Sonnet, offline):

> Read `docs/plans/rust-conversion/agent-brief.md`, then "Rules for this run" in `docs/plans/2026-11-18-ender3-klipper/README.md`. Do task D2 in `d-config.md`. The probe offset and machine answer are in `printer/ender3/MEASURED.md`. Do only that task.

E1 (once the cfg is pushed and `FIRMWARE_RESTART` is yours to run):

> Read `docs/plans/2026-11-18-ender3-klipper/README.md` ("Rules for this run"), then task E1 and its tripwires in `e-bringup.md`. I am at the printer. You do not send commands. Give me one step at a time, say what a correct result looks like, and wait for my paste. Stop on anything not in the tripwire table.

Panel (offline, any time): `Do task F1` (Sonnet), then F2, F3, F4 one at a time (Grok). F3 needs the cam id from you, so skip it until the cam is mounted.
