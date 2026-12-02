# Your steps

Agents cannot see the bench, flash a board, or run `sudo`. These are yours. Each step says what to write down. Paste results into chat for the agent to record, or write them under `## Bench log` in [`docs/devices/epaper-bt-node.md`](../../devices/epaper-bt-node.md) once A1 has made it, with the date.

## U1 Read the display controller

Before B5. Needs the display module in hand.

1. Look at the ribbon cable on the panel for a printed part number (the glass, not the driver board). Write down every marking you see. Common ones are `GDEH0154D67` or `GDEM0154E97LT` (an SSD1681 family part) and `GDEP015OC1` (the older IL3829 part).
2. Read the silk screen on the driver board: the supply range next to VCC, and which side of the BS jumper is 4-wire SPI.
3. Copy the Seeed XIAO ESP32-S3 pinout page into `references/vendor/hardware/` (a PDF or a saved page) and add a row to `references/vendor/VERSIONS.tsv`. If the LAFVIN or the controller's datasheet is available, copy it there too.
4. Record all of it in the note. If the marking is unreadable, say so. B5 stops without it.

## U2 Keep the fleet tools off the XIAO

Before the XIAO goes on USB, ever. `tools/fleetd.sh` and `cam-flash` treat any new ESP32-S3 as a cam and would flash the cam image onto it.

1. Plug the XIAO into USB with **`tools/fleetd.sh` not running**.
2. `tools/mesh.sh ports` lists it by its USB MAC and opens nothing. Write the MAC down.
3. `tools/mesh.sh cam-yield <mac>`. Check with `tools/mesh.sh fleet` that the row says yielded.
4. Opening a native-USB S3's port can drop it into download mode. That is fine for this board, but do not run `ports --read` or `identify` on it.

## U3 Confirm the audio adapter

Before C1 is run for real. The plan's default is the TP-Link UB500 (`2357:0604`), so the Realtek combo stays the AP and the not-pairable IoT seed.

1. `lsusb | grep -i -E '2357:0604|0bda:d723'` shows both. Say if the UB500 is not the stick you want to use, or is not plugged in.
2. Say yes or no to D8 in [README.md](README.md#decisions).

## U4 Network and token

Before C3's `init` and before B7 is flashed.

1. Pick a free address in `10.87.0.20`–`49` for the unit. Cams take the lowest free one in `21`–`49`, so choose from the top, such as `10.87.0.49`. `sudo ./tools/setup_iot_ap.sh reserve <xiao-wifi-mac> 10.87.0.49` refuses a duplicate. The Wi-Fi MAC is not the USB MAC: the XIAO prints it in its boot log, or take it from the AP's lease list after its first join.
2. `sudo ./tools/setup_iot_ap.sh allow <xiao-wifi-mac>`.
3. Create `firmware/desk/secrets.yaml`, mode `0600`, with `wifi_ssid: tallow-iot` and `wifi_password:` copied from `firmware/cam/secrets.yaml`. Do not paste either into chat.
4. After C3: `.venv/bin/python tools/desk_status.py init --device 10.87.0.49 --mac <receiver-mac>`. It writes the token to both files. Neither is printed.

## U5 Pair and listen

After C1. The receiver is charged and in pairing mode (see the teardown board's own instructions).

1. `./tools/setup_desk_audio.sh status` and paste the output.
2. `./tools/setup_desk_audio.sh pair <receiver-mac>`. Paste the output.
3. Play any audio. Say whether it comes out of the receiver's 3.5 mm jack, and whether the volume keys on the receiver change the level.
4. In another terminal run `sudo evtest` (or `sudo libinput debug-events`), pick the AVRCP device (a name containing the receiver's MAC or `AVRCP`), press play, next, and previous on the receiver, and paste the lines. This is the evidence C5 needs.
5. Say whether pressing play on the receiver paused your music player.
6. Write down the receiver's Bluetooth SoC part number if you can read it on the board.

## U6 Measure the button nodes (optional)

Only for B8. Skip it otherwise.

1. With the receiver powered and its battery connected, measure each of the three button nodes to the receiver's ground with a multimeter: released, and while held.
2. Write down six numbers. If any reads above 3.3 V, say so before wiring anything, because B8 then needs a divider.

## U7 Decide the XIAO power

Say whether the XIAO runs from its own LiPo (name the cell's capacity) or from USB-C only. This sets the expectations in [P5](d-build.md#p5-harden).

## U8 Look at a golden frame

After B3. Open one of `firmware/desk-core/tests/golden/*.pbm` in an image viewer (GIMP, `feh`, or `display`). Say whether the layout looks right. The goldens come from the code under test, so only your eye can tell that they are good.

## U9 Flash the bring-up image

After B5. The XIAO is on USB, [U2](#u2-keep-the-fleet-tools-off-the-xiao) is done, and the display is wired on a breadboard.

```bash
tools/mesh.sh desk-build --features bringup   # or the command B5 reports
tools/mesh.sh desk-flash <port> <elf> <bootloader> <partitions>
```

If the XIAO does not enumerate, hold BOOT while plugging it in. Report: does the panel show the border and `tallow desk`; do the ten counter updates run; the durations in the log; any ghosting you can see. Paste the log lines.

## U10 Flash the desk image

After B7, with U4 done.

1. Build and flash the same way as U9, without the bring-up feature.
2. On the bridge host, `.venv/bin/python tools/desk_status.py once` shows the JSON it would send. `curl http://10.87.0.49:8090/v1/health` should answer from this host.
3. Install the bridge: `./tools/install_desk_bridge.sh`, then `systemctl --user status tallow-desk-bridge`.
4. Play a track, and change it. Report how long the screen takes to follow.
