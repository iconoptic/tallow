# Creality Ender 3 (V4.2.2)

## This unit

Creality board V4.2.2, MCU GD32F303, CH340 on USART1 PA10/PA9. The stock 12864 LCD stays. The probe is a genuine CR Touch on the 5-pin header ([MEASURED.md](../../printer/ender3/MEASURED.md)). The machine is an Ender 3, not an Ender 3 Pro.

## Host

Raspberry Pi 4, MainsailOS, hostname `tallow-printer`, a LAN satellite host. Address `192.168.86.50`, SSH user `btgrant`.

Checked 2026-11-18. Debian 13 (trixie). Klipper `v0.13.0-642-g77d5d942e` (`77d5d942ed2fb6d3f688114f68d236ccd391bda7`). `vcgencmd get_throttled` was `throttled=0x0`. `log2ram` was inactive. `/dev/serial/by-id/` was absent. Klippy state was `error` (the MCU is not flashed). `http://192.168.86.50/` returned 200. `tools/printer.sh status` exited 0. Later the same evening the printer was plugged into the Pi and `status` exited 0 again. It saw one CH340 and recorded `PRINTER_SERIAL=/dev/serial/by-id/usb-1a86_USB_Serial-if00-port0` in `printer/ender3/host.env`. Klippy state was still `error`. `nftables` is active and `table inet tallow_printer` is present. `trusted_clients` is `127.0.0.1` and `192.168.86.3/32`.

There is no `/etc/nftables.d`; `printer/pi/harden.sh` writes `/etc/nftables.conf`. `unattended-upgrades` is not installed. A normal user cannot `nft list` (`Operation not permitted`); `tools/printer.sh status` treats the table as present when `nftables` is active and the rules file contains `table inet tallow_printer`.

## Firmware build

Built 2026-11-18 on `tallow-printer` from Klipper `77d5d942ed2fb6d3f688114f68d236ccd391bda7` (`v0.13.0-642-g77d5d942e`). `git status --porcelain` in `~/klipper` was empty before `make clean` and after `make -j4`. The image is `ender3-20261118-1908.bin`, 38460 bytes. The flash card gets `data/printer/fw/ender3-20261118-1908/ender3-20261118-1908.bin`.

Menuconfig, saved in [firmware.config](../../printer/ender3/firmware.config) after `make olddefconfig`:

- Enable extra low-level configuration options: yes
- Micro-controller Architecture: STMicroelectronics STM32
- Processor model: STM32F103
- Only 10KiB of RAM: no (`CONFIG_MACH_STM32F103x6` is not set)
- Disable SWD at startup: yes
- Bootloader offset: 28KiB (`CONFIG_STM32_FLASH_START_7000`, application address `0x8007000`)
- Clock Reference: 8 MHz crystal
- Communication interface: Serial (on USART1 PA10/PA9)
- Baud rate: 250000

`CONFIG_SERIAL_BAUD` lives in `src/Kconfig`. The other five symbols named in the plan live in `src/stm32/Kconfig`. All six are set. The linker maps ROM at `0x8007000` with length `0x10000` (Klipper's STM32F103 default). 38460 bytes is under that window and under the 60KB stop.

## Config

`printer/ender3/printer.cfg` and `macros.cfg` were written on 2026-11-20 and pass `tools/printer.sh validate`. They are provisional: `x_offset` is -47.5 (caliper on 2026-12-01 after a nozzle swap; it was -44.3), probe left of the nozzle, and `y_offset` is a placeholder of 0 until E1 measures it by jogging. Mesh bounds, the home position, and the screws are in [ARITHMETIC.md](../../printer/ender3/ARITHMETIC.md). `z_offset`, PID values, and the extruder `rotation_distance` are stock and wait for E1. The machine has stiffer springs, new knobs, and a glass bed, with stock axis limits. Not pushed. Klippy is in `error` on the Pi because it has no `printer.cfg` yet.

## Calibration

2026-11-19 (evening, from rustlan over the Moonraker API; the user was at the printer):

- Pushed `printer.cfg`, `macros.cfg`, `mainsail.cfg`. `firmware_restart` took Klipper to `ready`: the flashed GD32F303 build connects over the CH340.
- Cold temperatures read 24.2 C (nozzle) and 24.3 C (bed). `QUERY_ENDSTOPS`: X open, Y triggered, Z open. `QUERY_PROBE`: open, pin up and down. `BLTOUCH_DEBUG COMMAND=self_test` raised no error.
- `STEPPER_BUZZ` ran on X, Y, Z, and the extruder with no error. Motor directions were not watched, so they are not confirmed.
- `G28 X Y` homed both: positions 0, 0, endstops triggered. Z is not homed.
- `PID_CALIBRATE`: extruder at 210 C gave Kp 31.306, Ki 2.220, Kd 110.354. Bed at 60 C gave Kp 69.883, Ki 1.239, Kd 985.353. `SAVE_CONFIG` stored both, and `tools/printer.sh pull --force` brought them into `printer.cfg`.
- Not done: probe touch test, Y offset by jogging, Z homing, `PROBE_CALIBRATE`, `PROBE_ACCURACY`, screws, extruder e-steps, a first print.

2026-11-20 (first print attempt, stopped):

- `G28`, an automatic 5x5 mesh, and `PROBE_CALIBRATE` all ran. The mesh contacts spanned -0.59 to +0.36 mm at z_offset 0 (glass bed).
- The paper test gave drag at Z 0.51 against a probe trigger at Z 0.01, so z_offset would be -0.5. The user then reported the pin tip, deployed, just touching the bed while the nozzle sat a paper's thickness above it. Klipper's `[bltouch]` refuses a negative `z_offset` (`must have minimum of 0.0`), and saving it halted Klipper until it was removed. The config is back to `z_offset: 0`.
- Reading: the CR Touch pin tip hangs only about 0.1 mm below the nozzle tip, so the nozzle is pressed into the glass by the pin's trigger travel at every probe. The sensor sits too high on its bracket. The usual fix is to lower it about 2 mm. Not fixed yet. No print was started.
- `cube20.gcode` (hand-generated, 20 mm) and `first_layer_test.gcode` are in `printer/ender3/` and uploaded to the Pi.

2026-11-21 (spaghetti review; the 2026-11-20 reading above is partly wrong):

- Prints so far: two 8 h 20 min runs of `MY_FAV_PI_TOP_SNAP_R2a` completed (both spaghetti), then five attempts on 2026-11-21 cancelled within 50 to 440 s. Earlier runs ended in `klippy_shutdown` ([cam note](keyestudio-mb0200-s3-cam.md#printer-cam)).
- The sliced files carry PrusaSlicer's stock Ender 3 profile: Marlin start code (`G28`, `G1 Z0.28`, prime lines), no `PRINT_START`, a 0.12 mm first layer at 20 mm/s, and `M201`/`M203`/`M205`, which Klipper reports as `Unknown command` and ignores. `printer/ender3/slicer.md` has the settings to use instead.
- Live state during the review: `z_offset` still the placeholder `0`, a Z baby-step of -0.1 in `gcode_move`, extrusion at 104%, `rotation_distance` still the stock 34.406 (never calibrated), no screws levelling, `y_offset` still the placeholder.
- Two meshes of the same bed ten minutes apart (06:48 and 06:58) differed by up to 0.55 mm at the same points, and the second spanned 1.26 mm. The mesh survives `G28`, so a stale mesh was applied to every print.
- `PROBE_ACCURACY` at the centre, 10 touches: on a cooling bed (about 48 C) range 0.0725 mm and a steady climb from 0.490 to 0.5625, with the first reading after a `G28` at +0.5. After a 10 minute soak at 60 C, homed hot: first reading +0.005, range 0.035. Held at 60 C, a later run: 0.060 to 0.115, range 0.055. So the 0.5 mm discrepancy was the glass bed changing shape between hot and cold, not the probe mount, and the probe itself creeps about 0.01 mm per touch.
- Correction: the earlier "pin tip is only 0.1 mm below the nozzle, so the nozzle presses into the glass" reading came from a paper test on a bed whose temperature had changed. It is not established either way. Measure with `PROBE_SETUP` (hot, soaked) before changing the bracket.
- Klipper's `idle_timeout` (600 s) switched the bed off in the middle of a 10 minute soak. `printer.cfg` now sets `timeout: 1800`.
- Changes pushed 2026-11-21: `PRINT_START` heats and soaks the bed (`SOAK`, default 5 minutes), homes and meshes hot, and keeps the nozzle cold until after probing; new macros `PROBE_CHECK` (probe health, two runs 3 minutes apart) and `PROBE_SETUP` (hot paper test); `[bltouch]` averages two touches (`samples: 2`).

2026-11-21 (slicing centralized): `/slice` on the panel and `tools/slice_stl.py` slice an STL on rustlan with `printer/slicer/ender3-pla-0.2.ini` and check the result, so no slicer is configured on another machine ([guide](../../printer/ender3/slicer.md)). Checked on the live panel with a 20 mm cube: 1.4 s, `PRINT_START BED=60 EXTRUDER=210`, first layer 0.2 mm, and the file appeared in the printer's file list with the printer still in standby. Decision S7 (the panel only reads Moonraker) now has one exception: the upload of a checked G-code file, `print=false`. The panel sends no G-code and cannot start a print. Not yet printed from a file made this way.

## Clear a clog

2026-11-29: `tools/clear_nozzle.sh` heats the nozzle and pushes PLA through it in short chunks until Ctrl-C, or until `--max` millimetres. The header is the command source of truth.

```text
tools/clear_nozzle.sh
tools/clear_nozzle.sh --temp 210 --speed 2 --chunk 20 --max 2000
```

Defaults are 210 C, 20 mm at 2 mm/s, and a 2000 mm cap. `--max 0` means no length cap. It reads `PRINTER_ADDR` from `printer/ender3/host.env` (`PRINTER_ENV` overrides that path) and posts G-code to Moonraker on port 7125. It refuses unless Klipper's webhook state is `ready` and `print_stats.state` is `standby`, `complete`, or `cancelled`. It sets speed and flow back to 100%. If Z is already homed and below 35 mm, it raises Z to 40. On exit it retracts 3 mm, turns the heater off, and turns the part fan off. Nothing on this printer can see whether plastic is leaving the nozzle. Watch it, and press Ctrl-C when a strand appears. If the extruder clicks, or the filament stops at the drive gear, stop there: more extrusion grinds a flat into the filament.

## Printer cam

`printer-cam-0` (S3 cam, MAC `44:bd:8d:7a:51:60`) is on the Pi's USB, flashed on 2026-11-20, on `tallow-iot` at `10.87.0.21`, and shown on the panel's `/printer` page. State, the power warning, and the order of steps are in [the cam note](keyestudio-mb0200-s3-cam.md#printer-cam).

2026-11-21: a Logitech C310 (`046d:081b`) is also plugged into the Pi, as a second printer cam. It is 1280x720 at 10 fps, from `/dev/v4l/by-id/usb-046d_081b_90E4F8A0-video-index0` (the `/dev/videoN` numbers move). Crowsnest (`ustreamer`) served it until 2026-11-24, when `camtune` took port 8080. The Pi's nginx publishes it at `http://192.168.86.50/webcam/?action=stream` and `?action=snapshot`, and its firewall already lets rustlan reach port 80. The Pi copy of `crowsnest.conf` is saved as `printer/pi/crowsnest.conf` (the original is `crowsnest.conf.pre-tallow` beside it); `printer.sh push` does not move it, so edit the Pi's file and copy it back here. Two places show it:
- **Panel:** `data/panel/cams.json` has `{"id": "printer-usb", "address": "192.168.86.50", "place": "printer", "via": "crowsnest"}`, so `/printer` lists it beside `printer-cam-0`. `via` is the only way to take a house LAN address (`192.168.0.0/16`); the port (80) and the path are fixed in `host/tallowd/src/cams.rs`, and the panel asks in HTTP/1.0 because nginx chunk-encodes a stream for HTTP/1.1. Needs a panel built after 2026-11-21 (an older one refuses `via` and keeps its last good list). 58 frames in 8 s through the panel.
- **Mainsail:** a Moonraker webcam named `Printer USB` (`POST /server/webcams/item`, stored in Moonraker's database, so no restart and not in `moonraker.conf`) with the relative stream and snapshot URLs above. Moonraker's list is not in the repo. To add it again: `curl -X POST http://192.168.86.50:7125/server/webcams/item -H 'Content-Type: application/json' -d '{"name":"Printer USB","service":"mjpegstreamer","stream_url":"/webcam/?action=stream","snapshot_url":"/webcam/?action=snapshot","target_fps":10}'`.

2026-11-22: while a print is active, the Pi records a timelapse from that USB camera. `printer/pi/timelapse.py` polls Moonraker on localhost and saves a JPEG every 30 seconds from `http://127.0.0.1:8080/?action=snapshot` (the USB camera on port 8080, not the S3 cam). When the print completes, is cancelled, errors, or returns to standby, ffmpeg writes `~/printer_data/timelapse/<filename>-<utc>.mp4` and drops the oldest videos past 2 GiB. It sends no G-code and does not restart Klipper or Moonraker. Install it while the printer is idle: copy `printer/pi/timelapse.sh` and `printer/pi/timelapse.py` to the Pi and run `./timelapse.sh install`. The files stay on the Pi. The panel does not list them.

2026-11-24: the USB picture is sharpened on the Pi before it is served. `printer/pi/camtune.py` reads the C310, runs ffmpeg `unsharp=5:5:0.8:5:5:0.0,eq=contrast=1.12:saturation=1.06` (a luma unsharp mask, then a small contrast and saturation lift), and serves the same ustreamer paths on `127.0.0.1:8080` (`/?action=stream` and `/?action=snapshot`). nginx `/webcam/`, Mainsail, the panel, and the timelapse keep those URLs. `[cam 1]` in `printer/pi/crowsnest.conf` stays commented out so ustreamer does not take the device or the port. The user unit is `tallow-camtune.service` (nice 10, CPU quota 80% of one core). Install while the printer is idle: copy `printer/pi/camtune.sh` and `printer/pi/camtune.py` to the Pi and run `./camtune.sh install`. That restarts Crowsnest and does not restart Klipper, Moonraker, or nginx. The filter does not recover the missing lens; lower the unsharp amount if edges halo.

The S3 cam is not in Mainsail. Your browser cannot reach `tallow-iot`, and the panel's cookie is `SameSite=Strict`, so a page on the Pi's address cannot show a panel stream (plan G2 covers a scoped token). The USB webcam is in both places because it sits on the house LAN. The Moonraker status half of `/printer` is still F1 and F2 in the [plan](../plans/2026-11-18-ender3-klipper/f-panel.md).

## Panel

Not done yet.
