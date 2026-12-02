# E-paper Bluetooth desk unit

A Seeed Studio XIAO ESP32-S3 and a LAFVIN 1.54" e-paper module, beside a separate Bluetooth receiver. The plan is [the 2026-11-30 desk plan](../plans/2026-11-30-epaper-bt-node/README.md). The scaffold image was flashed on 2026-11-30. It prints `tallow-desk` and the free heap, then loops. No display driver is in that image.

## This unit

| Part | Role |
| --- | --- |
| Seeed Studio XIAO ESP32-S3 | Display node. Wi-Fi and BLE 5, 3.3 V logic, USB-C, LiPo pads. Not in the audio path. |
| LAFVIN 1.54" e-paper module | 200×200 black and white, HAT-style board, 8-pin header (VCC GND DIN CLK CS DC RST BUSY), BS jumper. The panel is write-only. |
| Bluetooth receiver board | A2DP sink, 3 buttons, 250 mAh 3.7 V LiPo (602025), USB-C charging, 3.5 mm out. |
| E-paper controller | Unknown. It is printed on the panel ribbon, not on the driver board. [U1](../plans/2026-11-30-epaper-bt-node/user-actions.md#u1-read-the-display-controller) reads it. |
| Receiver Bluetooth SoC | Unknown. |

The ItsyBitsy 32u4 and the Teensy 4.0 are not part of this unit.

## Wiring

4-wire SPI, the mode that uses DC. MISO stays unconnected. Set the module's BS jumper for 4-wire SPI and read the silk screen for which side that is. That side has not been read. On the Waveshare boards this module resembles, 4-wire SPI is BS low and is the factory setting. That is `unverified` for LAFVIN, so read the silk first.

![Wiring diagram: eight straight wires from the XIAO ESP32-S3 to the e-paper header](epaper-bt-node-wiring.svg)

The diagram draws the table below and nothing else. `tools/tests/test_desk_wiring.py` fails when the two disagree, so change the table first.

`references/vendor/hardware/` holds the ESP32-S3 datasheets and the Keyestudio MB0200 note. It does not hold a Seeed XIAO ESP32-S3 pinout, so every row below is unverified. The D-number to GPIO map is the one in [a-hardware.md](../plans/2026-11-30-epaper-bt-node/a-hardware.md). [U1](../plans/2026-11-30-epaper-bt-node/user-actions.md#u1-read-the-display-controller) asks for the Seeed page in that directory.

| Display pin | XIAO pin | GPIO | Notes |
| --- | --- | --- | --- |
| VCC | 3V3 | | unverified. Use 3V3. Read the module silk first. A HAT-style board often takes 3.3 V or 5 V, and the logic is 3.3 V either way. |
| GND | GND | | unverified |
| DIN | D10 | GPIO9 | unverified. SPI MOSI |
| CLK | D8 | GPIO7 | unverified. SPI SCK |
| CS | D1 | GPIO2 | unverified |
| DC | D5 | GPIO6 | unverified. Not D2: GPIO3 is a strapping pin |
| RST | D4 | GPIO5 | unverified |
| BUSY | D3 | GPIO4 | unverified. Input. The driver reads it with a timeout |

Pins kept free: D2 (GPIO3, strapping), D9 (GPIO8, SPI MISO, unused because the panel is write-only), D0 (GPIO1), D6 (GPIO43), and D7 (GPIO44). Those names are unverified with the table. Do not put a button on D6: GPIO43 is UART0 TX, and the S3's ROM prints its boot banner there on every reset whatever the console setting. The optional tap uses D0, D9, and D7.

The optional button tap is not connected. It is only for long-press or extra functions handled on the XIAO, and it cannot send a button to the host. Do not connect it until [U6](../plans/2026-11-30-epaper-bt-node/user-actions.md#u6-measure-the-button-nodes-optional). A button node may idle near the receiver's battery voltage, up to 4.2 V, and the S3's pins are 3.3 V parts. It also needs a common ground between the two boards, which joins two battery systems. The tap is high impedance: a 100 kΩ series resistor on each line, and the XIAO's input only listens.

| Receiver button | XIAO pin | GPIO | Notes |
| --- | --- | --- | --- |
| Play / pause | D0 | GPIO1 | unverified. Not connected |
| Next | D9 | GPIO8 | unverified. Not connected |
| Previous | D7 | GPIO44 | unverified. Not connected |

## Power

| Item | Plan |
| --- | --- |
| Receiver | Its own 250 mAh LiPo and charger, as shipped. Untouched. |
| XIAO | Its own cell on the BAT pads, charged by its USB-C, or USB-C power only. Not chosen. [U7](../plans/2026-11-30-epaper-bt-node/user-actions.md#u7-decide-the-xiao-power). The cell size is not chosen. |
| Display | Powered from the XIAO's 3V3 pin. The panel draws current only while it refreshes, and the driver puts it into deep sleep after every refresh. That driver is not written. |
| Common ground | None in v1. The two boards share nothing electrically unless the button tap is wired. |

Battery life is not estimated. [P5](../plans/2026-11-30-epaper-bt-node/d-build.md#p5-harden) measures it. Wi-Fi modem sleep with a listening server is the largest draw, and the figure belongs here with its date once it is measured.

## Audio path

Audio goes from this host to the receiver over Bluetooth Classic (A2DP). The XIAO is not in that path. It has no Bluetooth Classic and cannot be an A2DP source. The receiver's three buttons reach the host as AVRCP. In v1 they are not wired to the XIAO. [U5](../plans/2026-11-30-epaper-bt-node/user-actions.md#u5-pair-and-listen) is the listen check. Nothing has been paired.

`tools/setup_desk_audio.sh` pairs one named MAC on the TP-Link UB500 (`2357:0604`). On 2026-11-30 that stick and the Realtek combo (`0bda:d723`) were different USB devices, and the default Bluetooth controller was the combo. `bluetoothctl` 5.87 has `select` and no `--controller` flag. The script selects the UB500 and sends `power`, `scan`, `pair`, `trust`, `connect`, and `remove` only after `show` reports that controller. Pairable is turned off on every exit. The UB500's pairable timeout is 60 seconds.

Starting `bluetoothctl` registers an agent, and that agent marks every adapter pairable while the process is open. A short session on 2026-11-30 did that on both adapters; both were not pairable again after the process quit. The script keeps setting the combo's Pairable and Discoverable properties back to false for the whole window. It does not scan, pair, or connect on the combo, and it does not edit `secrets/iot-ble/accept_macs`.

`status` is read-only and needs no `sudo`. `--adapter` is only for `status`. `--dry-run` prints the `bluetoothctl` commands and sends none. The script has not been run to pair a receiver.

```bash
./tools/setup_desk_audio.sh status
./tools/setup_desk_audio.sh pair <receiver-mac>
./tools/setup_desk_audio.sh forget <receiver-mac>
```

## Status path

The host pushes status to the XIAO. The XIAO does not poll. The only interface is [contract.md](../plans/2026-11-30-epaper-bt-node/contract.md). The plan puts the XIAO on `tallow-iot` as a Wi-Fi station, with no mesh key, no ESP-NOW, and no Bluetooth. The image scaffold prints its name and the free heap. It does not join Wi-Fi yet.

`tools/desk_status.py` is the bridge. `init` writes `data/desk/config.json` (mode `0600`, directory `0700`) and a `desk_token` line in `firmware/desk/secrets.yaml` (mode `0600`), and prints neither. `once` prints the JSON it would send and sends nothing. `run` posts when the snapshot changes and at least every 15 seconds. A refused connection backs off 1, 2, 4, 8, then 15 seconds, and the next post waits for `GET /v1/health`. A `401` is logged once and pushing stops without exiting, so the user service does not restart onto the same token. `volume_pct` is null. The real BlueZ and MPRIS readers have no unit test. Nothing here has been run against a device or a live bus.

The user service is `tools/tallow-desk-bridge.service`, installed by `tools/install_desk_bridge.sh` into `~/.config/systemd/user/`. That script has not been run. On 2026-11-30 the user manager's environment included `DBUS_SESSION_BUS_ADDRESS`, so a user service on this login can see the session bus.

Network and token, copied from [U4](../plans/2026-11-30-epaper-bt-node/user-actions.md#u4-network-and-token). The Wi-Fi MAC is not the USB MAC.

```bash
sudo ./tools/setup_iot_ap.sh reserve <xiao-wifi-mac> 10.87.0.49
sudo ./tools/setup_iot_ap.sh allow <xiao-wifi-mac>
.venv/bin/python tools/desk_status.py init --device 10.87.0.49 --mac <receiver-mac>
./tools/install_desk_bridge.sh
```

## Bench log

2026-11-30, `tools/mesh.sh ports` with no `--read` (opens no port):

| Port | Name | USB path | MAC | Device |
| --- | --- | --- | --- | --- |
| `/dev/ttyACM0` | `unknown` | `12` | `44:bd:8d:ed:58:c0` | `USB_JTAG_serial_debug_unit` |
| `/dev/ttyUSB0` | `node-0 (unverified)` | `7` | `-` | CP2102 |

A second Espressif `303a:1001` was on USB path `5`, serial `44:bd:8d:7c:20:c4`. `firmware/mesh/boards.tsv` already names that MAC `toby-cam-3` and marks it yielded. It had no `/dev/ttyACM*` node in this listing. `tools/fleetd.sh` was not running. No port was opened. Nothing was flashed, and `cam-yield` was not run.

2026-11-30, after a reset. `tools/mesh.sh ports` with no `--read` (opens no port):

| Port | Name | USB path | MAC | Device |
| --- | --- | --- | --- | --- |
| `/dev/ttyACM0` | `unknown` | `12.4.4` | `44:bd:8d:ed:58:c0` | `USB_JTAG_serial_debug_unit` |
| `/dev/ttyUSB0` | `node-0 (unverified)` | `7` | `-` | CP2102 |

`tools/fleetd.sh` was not running. No port was opened. `tools/mesh.sh cam-yield 44:bd:8d:ed:58:c0` wrote catalog row `yielded-58c0` (`external` true, `flash_ok` false). `firmware/mesh/boards.tsv` notes `yielded. cam-flash refuses it.` `tools/mesh.sh fleet` lists that name. Nothing was flashed in that step.

2026-11-30, `tools/mesh.sh desk-flash /dev/ttyACM0` with the release elf, its bootloader, and `firmware/desk/partitions.csv`. espflash reported esp32s3 revision v0.2, 8 MB flash, MAC `44:bd:8d:ed:58:c0`, erased otadata, and wrote 358,368 bytes into the 3,145,728-byte slot. The elf is the scaffold from earlier that day. It does not link the Wi-Fi password or the token. The serial log was not read after the write.

2026-11-30, Bluetooth adapters, read-only except as noted. USB `2357:0604` and USB `0bda:d723` were different controllers. The default controller was the combo. `bluetoothctl` 5.87 has `select` and no `--controller`. One short `bluetoothctl` session registered an agent and both adapters reported Pairable yes; both were Pairable false again after it quit. Nothing was paired. No receiver button names were captured.

2026-12-01, display on the printer Pi (`tallow-printer`, Raspberry Pi 4) after the XIAO wiring got warm. The user pushed the module onto the Pi header. SPI was already on (`/dev/spidev0.0`, `dtparam=spi=on`), so nothing was changed on the Pi and nothing was rebooted. `tools/epaper_panel_test.py` runs from the host through ssh and installs nothing on the Pi. With the Waveshare HAT pins (BUSY GPIO24, RST GPIO17, DC GPIO25, CS CE0), `probe` found BUSY **floating** (0 with the Pi's pull-down, 1 with pull-up), so the module was not driving it. A passive scan of GPIO4-6, 12, 13, and 16-27 found one driven line: GPIO17 read 0 with either pull. That fits an unpowered module clamping a connected RST, or a wire shorted to ground. It is not proof of either. `pattern --blind` (SSD1681 init, fixed delays) then sent a full refresh with no error. The panel was not seen by the agent. The Pi reported `throttled=0x0` before and after. Whether the screen changed, and what the module's silk screen says, are open.

## Build

Host-testable logic is `firmware/desk-core` (`#![forbid(unsafe_code)]`). The modules besides the crate root are empty. One host test passes: `the_library_builds_on_the_host`. The ESP-IDF image is `firmware/desk` (`tallow-desk`), built in the cam's pinned image (`espressif/idf-rust:esp32s3_1.95.0.0`, ESP-IDF v5.5.5). `main.rs` prints `tallow-desk` and the free heap, then loops. `sdkconfig.defaults` is an 8 MB DIO flash, no PSRAM enabled, `CONFIG_BT_ENABLED=n`, and an 8192-byte main task stack (`CONFIG_ESP_MAIN_TASK_STACK_SIZE`, a starting value that B7 measures). The build reads no mesh key and no `ota.pub`. `partitions.csv` gives `app0` and `app1` each `0x300000`. It writes `wifi_ssid.bin`, `wifi_password.bin`, and `desk_token.bin` into the cargo output directory at mode `0600`. The scaffold does not link those bytes into the program. The tree that holds them is locked down in [docs/04](../04-firmware-liberation-and-network-isolation.md#mesh-nodes).

`desk-build` reads gitignored `firmware/desk/secrets.yaml` (`wifi_ssid`, `wifi_password`, `desk_token`). The SSID has to be `tallow-iot`, the password at most 64 bytes, and the token 32 hex characters. A bad file fails the build and the message names the key, not the value. `desk-check` does not read that file. `tools/mesh.sh check` without `--fast` builds this image from a throwaway secrets file (SSID `tallow-iot`, a dummy password, a dummy token). `firmware/desk/target/` is gitignored. `desk-flash` writes the named elf, bootloader, and partition table at an 8 MB flash size, erases otadata, and reserves no address. It was run once on 2026-11-30, on `/dev/ttyACM0`.

```bash
tools/mesh.sh desk-check
tools/mesh.sh desk-build
tools/mesh.sh desk-size
tools/mesh.sh desk-flash <port> <elf> <bootloader> <partitions>
```

Resolved on 2026-11-30: `serde` 1.0.229, `serde_json` 1.0.154, and `embedded-graphics` 0.8.2 (`firmware/desk-core/Cargo.lock`). `esp-idf-svc` is 0.53, with the same features as the cam. `embuild` is 0.33.7.

## Not done

- The scaffold is on the XIAO. No display is wired by this note, and there is no enclosure. The boot line was not read back.
- The e-paper controller and the receiver's Bluetooth SoC are unknown.
- The pin table is unverified. No Seeed XIAO pinout is in `references/vendor/hardware/`.
- The BS jumper side has not been read off the silk screen.
- XIAO power is not chosen ([U7](../plans/2026-11-30-epaper-bt-node/user-actions.md#u7-decide-the-xiao-power)).
- The button tap is not wired ([U6](../plans/2026-11-30-epaper-bt-node/user-actions.md#u6-measure-the-button-nodes-optional)).
- `44:bd:8d:ed:58:c0` is yielded as `yielded-58c0` (2026-11-30). `cam-flash` and `fleetd` refuse it. Do not run `ports --read` or `identify` on `/dev/ttyACM0`.
- The receiver is not paired. `tools/setup_desk_audio.sh` is written and has not been run for real ([U5](../plans/2026-11-30-epaper-bt-node/user-actions.md#u5-pair-and-listen)). Button names are not recorded, so the button path is not chosen.
- No `tallow-iot` reservation and no desk token. `tools/desk_status.py` and `tools/install_desk_bridge.sh` are written and have not been run ([U4](../plans/2026-11-30-epaper-bt-node/user-actions.md#u4-network-and-token)).
- The image on the board is the scaffold, not the display bring-up. [P2](../plans/2026-11-30-epaper-bt-node/d-build.md#p2-display-bring-up) still needs the display driver.
