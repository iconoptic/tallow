# Ender 3

Config for the Ender 3 (Creality V4.2.2) that runs Klipper on the `tallow-printer` Pi.
`printer.cfg` is not here yet. The probe offset is still empty, so D2 did not write it. `PRINTER_SERIAL` is `/dev/serial/by-id/usb-1a86_USB_Serial-if00-port0` ([Config](../../docs/devices/creality-ender3-v422.md#config)). Machine, probe, network, and slicer are in [MEASURED.md](MEASURED.md).

`tools/printer.sh validate` batch-checks a config in the rootless image `tallow-klipper-validate:<first 12 hex digits of KLIPPER_COMMIT>`, with no network. `validate --stock` checks Klipper's stock Ender 3 Pro 2020 file. `push` and `pull` move `printer.cfg`, `macros.cfg`, and `mainsail.cfg` when that file is present. On the Pi, `mainsail.cfg` is a symlink; `pull` stores the file it points at. `pull` also writes `.synced` here and a copy under gitignored `data/printer/pulled/`. `push` runs `validate` first, refuses while a print is active, and refuses if the Pi copy differs from `.synced`. It does not restart Klipper. The user runs `push`.

`tools/printer.sh status` reads the Pi and exits 0. `fw-fetch` copies the MCU build into gitignored `data/printer/fw/`. Menuconfig is `firmware.config`. The image path is in the [device note](../../docs/devices/creality-ender3-v422.md#firmware-build).
