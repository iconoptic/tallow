# A: Hardware and wiring

Wiring is the user's. The one agent task here writes it down so every later task reads one table.

## Wiring

XIAO ESP32-S3 to the LAFVIN module, 4-wire SPI (the mode that uses DC). Set the module's BS jumper for 4-wire SPI, and read the silk screen to see which side that is. On the Waveshare boards this module resembles, 4-wire SPI is BS low and is the factory setting. That is `unverified` for LAFVIN, so read the silk first. The display is write-only, so MISO stays unconnected.

| Display pin | XIAO pin | GPIO | Notes |
| --- | --- | --- | --- |
| VCC | 3V3 | | Read the module's silk screen first. A HAT-style board often takes 3.3 V or 5 V, and the logic is 3.3 V either way. Use 3V3. |
| GND | GND | | |
| DIN | D10 | GPIO9 | SPI MOSI |
| CLK | D8 | GPIO7 | SPI SCK |
| CS | D1 | GPIO2 | |
| DC | D5 | GPIO6 | Not D2: GPIO3 is a strapping pin |
| RST | D4 | GPIO5 | |
| BUSY | D3 | GPIO4 | Input. The driver reads it with a timeout |

![Wiring diagram](../../devices/epaper-bt-node-wiring.svg)

The D-number to GPIO map is from memory of the Seeed pinout. Check it against the vendor pinout before anything is soldered. If `references/vendor/hardware/` has no copy, A1 marks the whole table `unverified`, and [U1](user-actions.md#u1-read-the-display-controller) asks the user to copy the Seeed page there and add a row to `references/vendor/VERSIONS.tsv`.

Pins kept free: D2 (GPIO3, strapping), D9 (GPIO8, SPI MISO, unused because the panel is write-only), D0 (GPIO1), D6 (GPIO43), and D7 (GPIO44). The console is the native USB serial, so GPIO44 (UART0 RX, an input) is free. **Do not put a button on D6.** GPIO43 is UART0 TX, and the S3's ROM prints its boot banner there on every reset whatever the console setting, so a wire on it would drive the receiver's button node. The optional tap uses D0, D9, and D7.

## Optional button tap

Only if the user wants long-press or extra functions handled on the XIAO ([B8](b-firmware.md#b8-local-button-handling-optional)). It changes only what the unit does on its own. It cannot send a button to the host ([contract.md](contract.md#optional-the-events-route-phase-p5)).

| Receiver button | XIAO pin | GPIO |
| --- | --- | --- |
| Play / pause | D0 | GPIO1 |
| Next | D9 | GPIO8 |
| Previous | D7 | GPIO44 |

Do not connect these until [U6](user-actions.md#u6-measure-the-button-nodes-optional) is done. A button node may idle near the receiver's battery voltage, up to 4.2 V, and the S3's pins are 3.3 V parts. It also needs a common ground between the two boards, which joins two battery systems. The tap is high impedance: a 100 kΩ series resistor on each line, and the XIAO's input only listens.

## Power

| Item | Plan |
| --- | --- |
| Receiver | Its own 250 mAh LiPo and charger, as shipped. Untouched. |
| XIAO | Its own cell on the BAT pads, charged by its USB-C, **or** USB-C power only. The user decides in [U7](user-actions.md#u7-decide-the-xiao-power). The cell size is not chosen yet. |
| Display | Powered from the XIAO's 3V3 pin. The panel draws current only while it refreshes, and the driver puts it into deep sleep after every refresh. |
| Common ground | None in v1. The two boards share nothing electrically unless the button tap is wired. |

Battery life is not estimated here. [P5](d-build.md#p5-harden) measures it. Wi-Fi modem sleep with a listening server is the largest draw, and the figure belongs in the device note with its date.

## Assembly

Order, so a fault is found at the step that causes it:

1. Receiver alone: charge it, pair it, play sound ([U5](user-actions.md#u5-pair-and-listen)).
2. XIAO on USB with no display: flash the first image ([P2](d-build.md#p2-display-bring-up)).
3. Display wired to the XIAO on a breadboard, still outside the enclosure.
4. Both boards in the enclosure. The enclosure is not designed here. Leave the receiver's buttons, its USB-C port, and its 3.5 mm jack reachable, and keep the XIAO's antenna away from the receiver's battery.

## A1 Write the device note

- **Tier:** Grok 4.7 `low`.
- **Read:** this file, the "Parts", "Shape", and "Decisions" sections of [README.md](README.md), and the headings of `docs/devices/esp32-devkit.md` for the house style (`grep -n '^#' docs/devices/esp32-devkit.md`).
- **Files:** new `docs/devices/epaper-bt-node.md`.
- **Do:** Write the note with these sections: `## This unit` (parts, and the two unidentified chips marked unknown), `## Wiring` (the table above, with each row marked `unverified` unless `references/vendor/hardware/` holds the pinout), `## Power`, `## Audio path`, `## Status path` (link to [contract.md](contract.md), no copy of it), `## Bench log` (empty, dated entries go here), and `## Not done`. State plainly that nothing has been built or flashed. Add no behaviour that this plan has not decided. Do not edit `CLAUDE.md`, `AGENTS.md`, or `README.md`: [D1](d-build.md#d1-docs-and-status) does that.
- **Done when:** `tools/mesh.sh check --fast` passes. Every pin in the note matches the table above. Every internal link resolves (`grep -o '](\.[^)]*)' docs/devices/epaper-bt-node.md` and check each path exists).
- **Stop if:** `references/vendor/hardware/` holds a pinout that disagrees with the table. Report the difference and change nothing.

**Done (2026-11-30).** `docs/devices/epaper-bt-node.md` is written. `references/vendor/hardware/` has the ESP32-S3 datasheets and the MB0200 note, not a Seeed XIAO pinout, so every pin row is `unverified`. `tools/mesh.sh ports` (no `--read`) saw `/dev/ttyACM0` as `unknown`, MAC `44:bd:8d:ed:58:c0`. Nothing was flashed. The fmt failure that blocked the first check is fixed, and `tools/mesh.sh check` passed.
