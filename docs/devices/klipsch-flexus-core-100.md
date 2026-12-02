# Klipsch Flexus Core 100

Soundbar in this house. It speaks Bluetooth LE for the Klipsch Connect Plus app and for its remote, and Classic Bluetooth for phone audio. It has no Wi-Fi. A 2026-11-30 search found the published Flexus integrations speak HTTP on a Cast-announced bar, and a finished BLE map only for The Fives, Sevens, and Nines. This unit has no published command set of its own. The panel page `/soundbar` drives the characteristics a same-day remote listen moved, and it says which of those names are still a guess. This note is the 2026-11-02 GATT fingerprint, the vendor values, that cousin-map hypothesis, the listen, and the control tool. LE Audio volume also answers. Power, night, and EQ are still unmapped.

## This unit

Read from the bar on 2026-11-02, host seed adapter `hci0` (TP-Link UB500, USB `2357:0604`). The Realtek combo (`hci1`) was powered off. The connect and the reads succeeded on the first try.

| Field | Value |
| --- | --- |
| Advertised name | `Klipsch Flexus Core 100` |
| GATT device name | `Klipsch Flexus Core 100` |
| BLE address | `DC:00:00:11:A0:38` |
| Classic address | `23:00:00:11:A0:38` |
| Manufacturer string | `Klipsch Group, Inc.` |
| Model | `1072051` |
| Hardware revision | `0.5.0` |
| Firmware revision | `1.2.3` |
| Software revision | `1.1.2` |
| RSSI at the scan | −74 dBm |

The Device Information strings other than the name are fixed-width and NUL-padded: manufacturer 40 bytes, model and the three revisions 20 bytes each. The serial string is readable the same way and is left out of this note. Firmware `1.2.3` is the floor Klipsch names for installer-mode IR. This read did not change that mode.

The mesh inquiry that first heard the Classic address is in [docs/01](../01-bluetooth-server-hardware-and-proxies.md). The map tests group the two addresses as one speaker.

## Advertisement

Company id `2042` (`0x07FA`), assigned to Klipsch Group, Inc. in the Bluetooth SIG company identifiers. One advertised service UUID, `000007fa-0000-1000-8000-00805f9b34fb`, the same number in the 16-bit form.

Manufacturer payload, 15 bytes:

```text
10 5b b3 01 00 00 00 00 23 00 00 11 a0 38 00
```

Bytes 8–13 are the Classic address. [The Three Plus](https://github.com/hbldh/bleak/issues/1491) advertises the same company id and the same 15-byte shape, with `b2` in the third byte. That speaker also exposes the `da6d0f*` services below. Command payloads for the Three Plus and for this bar are unpublished. The Fives family, which shares the UUID base, is the hypothesis in the section below.

## GATT

Eighteen primary services. Nine are assigned LE Audio or GAP services. Nine are vendor services. Common Audio (`00001853`) listed no characteristics.

| Service | UUID | What was read |
| --- | --- | --- |
| Volume Control | `00001844-0000-1000-8000-00805f9b34fb` | Volume State `c2 00 50`, Volume Flags `01` |
| TMAP | `00001855-0000-1000-8000-00805f9b34fb` | Role `08 00` (unicast media receiver) |
| Coordinated Set | `00001846-0000-1000-8000-00805f9b34fb` | Size `01`, rank `01`, SIRK present with type byte `01` (encrypted). The SIRK bytes are left out of this note |
| PACS | `00001850-0000-1000-8000-00805f9b34fb` | Sink locations `03 00 00 00` (front left and front right). Source locations `01 00 00 00` (front left). Supported contexts `07 00 07 00` |
| Audio Stream Control | `0000184e-0000-1000-8000-00805f9b34fb` | Not read |
| Generic Access | `00001800-0000-1000-8000-00805f9b34fb` | Appearance `00 00`. Preferred connection interval 30–50 ms, latency 0, timeout 4 s (`18 00 28 00 00 00 90 01`) |

Volume State is the standard three-byte layout: setting `0xC2` (194 of 255), mute `0`, change counter `0x50`. Volume Flags `01` is the persisted-setting bit. The Volume Control Point (`00002b7e`, handle 68, write) was not written.

The vendor services use base `da6d0fxx-0d18-442c-babe-f85b5baa6f11` except two `e49a25f8` services. Handles are what BlueZ reported on this connect.

| Service UUID | Characteristics (short id, properties, handle) |
| --- | --- |
| `da6d0f01-…` | `02` r/w/n 137, `03` r/w/n 140, `04` r/w/n 143, `05` r/w/n 146, `09` r/w/n 149, `13` r/n 152, `14` r/w/n 155, `15` r/w/n 158, `16` r 161, `17` r/w 163, `18` r/n 165, `19` r 168, `20` r 170, `21` r/n 172, `22` r/n 175, `23` r/n 178, `24` r/w/n 181, `25` r/n 184, `26` r/w/n 187, `27` r/w/n 190, `2c` r/w/n 193 |
| `da6d0fa1-…` | `a2` r/w/n 113, `a3` r/w/n 116, `a4` r/w/n 119, `a5` w 122, `a6` w 124 |
| `da6d0fb1-…` | `b2` r/w/n 127, `b3` w/n 130, `b4` w/n 133 |
| `da6d0fc1-…` | `c2` n 93, `c3` r/n 96, `c4` r 99, `c5` n 101, `c6` w/n 104, `c7` w/n 107, `ca` r 110 |
| `da6d0fd1-…` | `d2` r/w/n 197, `d3` w/n 200, `d4` w/n 203, `d5` r/w/n 206, `d6` n 209, `d7` n 212, `d8` r/w 215, `d9` r 217 |
| `da6d0fe1-…` | `e3` w/n 220, `e4` r/n 223, `e5` r/w/n 226, `e6` r/w/n 229, `e7` r/w/n 232, `e8` r/w/n 235, `e9` r/w 238, `ea` r/w/n 240, `eb` r/w 243 |
| `da6d0f31-…` | `32` w/wnr 246, `33` r/wnr/n 248 |
| `e49a25f8-f69a-11e8-8eb2-f2801f1b9fd1` | `e49a25e0-…fd1` w/wnr 252, `e49a28e1-…fd1` n 254 |
| `e49a25f8-f69a-11e8-8eb2-f2801f1b9fd2` | `e49a25e0-…fd2` w/wnr 74, `e49a28e1-…fd2` n 76 |

`r` read, `w` write, `wnr` write-without-response, `n` notify. The same `e49a25f8-…fd1` pair shows up on watches that are not Klipsch, so that pair is a chip service sitting beside the `da6d0f*` map. The Three Plus public logs list `da6d0fc1`, `da6d0fa1`, `da6d0fb1`, `da6d0f01`, `da6d0fd1`, `da6d0fe1`, and one `e49a25f8-…fd1`. This bar adds `da6d0f31`, the second `e49a25f8` (`…fd2`), and the LE Audio services.

## Vendor values (2026-11-02, second read)

`tools/klipsch_ble.py snapshot` read every readable characteristic except the serial string and the SIRK. The output is gitignored under `data/klipsch/`. Several vendor values are plain text:

| Char | Value | Reading |
| --- | --- | --- |
| `fd9` | `["1","TV","2","BT","3","DGTL","5","USB",]` | Input table: id and label |
| `fd8` | `"BT"` | Current input label |
| `fd2` | `02 00` | Current input id (2 = BT) on this read. The watch writes this characteristic as `<id> 00`, and `/soundbar` uses that write |
| `fca` | `DSP,1.2.3,BT,1.1.2,HDMI,0.18.0` | Firmware per chip |
| `fe6` | `Klipsch Flexus Core 100`, NUL-padded | Device name. Writable, so it is probably the rename path |
| `f20` | JSON list with ids 0–3, each `"Con":"0"` | Wireless sub and surround slots. Nothing is paired |
| `fa4` | `<1><6><2><6>…<15><12>` | Id and level pairs. The meaning is unknown |
| `fc3`, `fc4` | `{"volume": 0,"input": to be do}`, `{"req": to be do}` | Firmware stubs |
| `f17` | `00 e8 03 07 00`, repeated for ids 0–6 | Seven records, each id, `0x03e8` (1000), `07`, `00` |

The one-byte values (`f02` `0a`, `f03` `0c`, `fea` `0a`, `f24` `02`, `f27` `01`, `fe8` `02`, and others) were unnamed on this read. `f26` is the dialog row in the watch table, and the page label is still a guess. Power, night, EQ, and `f24` are still unnamed. `e8` stays unwritten.

## Prior art (2026-11-30)

Two public lines exist. Neither one is this bar's command set. The page below is this unit's own listen, and `e8` stays unwritten.

[ilia-ae/klipsch_flexus](https://github.com/ilia-ae/klipsch_flexus) is a Home Assistant integration for Flexus CORE 100, 200, and 300. Every command is HTTP `GET /api/getData` and `POST /api/setData` on a bar that announces over Google Cast. The maintainer tests a CORE 300. This unit has no Wi-Fi, so that API has nowhere to connect. Firmware here is `1.2.3`, read over BLE, which is a different versioning line from the `1.1.3.x` Cast firmware that integration signs.

[Nixer1337/KlipschRemote](https://github.com/Nixer1337/KlipschRemote) and [widapro/klipsch-ble-ha](https://github.com/widapro/klipsch-ble-ha) decode BLE for The Fives, Sevens, and Nines (`com.klipsch.connect`). They use this bar's vendor base, `da6d0fxx-0d18-442c-babe-f85b5baa6f11`. Their model table is `1067563`, `1071199`, `1071200`, and `1071482`. Model `1072051` is absent. A 2026-11-30 search found no published Flexus Core 100 GATT write payloads.

The Fives map is a hypothesis against the 2026-11-02 read. The page writes only the characteristics in the watch table. `e8` stays unwritten.

| Fives meaning | Char | What this bar showed |
| --- | --- | --- |
| Input, one byte `0`–`6` (`1` TV, `2` Bluetooth, `3` optical, `5` USB, plus aux `4` and phono `6`) | `d2` | `fd9` lists `1` TV, `2` BT, `3` DGTL, `5` USB. `fd2` read `02 00`, two bytes, while the input was BT. `fd8` was the label `"BT"` |
| Bass, byte = level + 10, so `0a` is 0 dB | `02` | `f02` was `0a` |
| Mid, same offset | `03` | `f03` was `0c`, which would be +2 dB |
| Treble, same offset | `04` | Present (`04` r/w/n). The stored one-byte list does not name its value |
| Night, `0`/`1` | `05` | Present. Value not identified |
| Vocal / dialog, `0`–`3` | `06` | This service list has no `06`. The watch puts dialog on `f26`, and the page label is a guess |
| Sub mute, dynamic bass, sub invert | `09`, `14`, `15` | Present. Values not identified |
| Master volume, one byte `0`–`36` | `a2` | Present. `/soundbar` steps this byte. LE Audio volume, `0`–`255`, still answers from the tool and is a separate path |
| Play/pause, next, previous | `b2`, `b3`, `b4` | Present, same properties as the Fives transport service. The page writes them; see the watch table |
| Auto standby | `e5` | Present. Value not identified |
| Device name | `e6` | `fe6` is the name, NUL-padded |
| Factory reset, write `00` | `e8` | `fe8` read `02`. Leave `e8` unwritten |
| Power on | absent on current Fives firmware | Unmapped here too. The power press on a `watch` is what shows whether BLE stays up in standby |

## Watch (2026-11-30)

`tools/klipsch_ble.py watch --seconds 180` on `hci0`, with the remote in use and the host connected at the same time. The remote kept working, so this bar accepts the host and the remote together. The lines below are the values that changed after the opening notify dump. Repeats of an unchanged byte are a press that did not move that characteristic, or a re-notify.

| Char | What changed | Panel |
| --- | --- | --- |
| `a2` | Stepped by one, through `14`–`21` hex (20–33). One notify was `50` hex and the next step returned to `1f` | Volume. The page steps this byte. It is the remote's volume, separate from LE Audio |
| `a3` | `00` and `01` | Mute |
| `d2` | `01 00`, `02 00`, `03 00` | Input. First byte is the id from `fd9` (1 TV, 2 BT, 3 digital). USB is `05` in that table and was not pressed |
| `f26` | `03`, then `00`, `01`, `02` in about a second | Dialog, four steps. The page labels them Off, Low, Medium, High. That name is the guess to correct |
| `b2` | `00` and `01` | Play / pause. The page writes `01`, which is the Fives toggle |
| `b3` | `00` once, near the end | Next. The page writes `00`. Previous is `b4` with the same write, and `b4` did not notify |
| `f02` | Stayed `0a`, including repeats | Not on the page. The Fives bass reading (0 dB) is still only a hypothesis |
| `f04` | `00` in the dump, never changed | Not on the page |
| `f05` | Stayed `00`, one repeat | Not on the page. Night is still unnamed |
| `f24` | Flipped between `02` and `01` | Not on the page. Two values, no name yet |
| `e7`, `d5` | Each moved once, overlapping | Not on the page. They may be power, and nothing writes them |
| `e8` | Unchanged `02` | Not written. The Fives client uses it as factory reset |

## Panel

`/soundbar` on the house LAN. `GET /soundbar` without a cookie is 303 to `/login`. `GET /api/soundbar` and `POST /api/soundbar` are 401 `{"detail":"login"}` without a cookie, and 404 `{"detail":"not found"}` on the agent socket. The page calls `tools/klipsch_ble.py serve`, which holds one link on `hci0` to `DC:00:00:11:A0:38` and drops it after 90 seconds with no command. If the bar drops the link, `serve` exits (`set_disconnected_callback`) and that call drops the dead link and starts one new `serve` before it returns. A refused command does not start another link. The page ignores a poll that is already running. After the bar has been seen, a failed poll says "Reconnecting." and leaves the last volume, input, and dialog in place. The agent socket does not see the page. A wrong name on the dialog row is the correction this page is waiting for. Power, night, EQ, and `f24` are not on the page. Power stays on the remote. `e8` stays unwritten.

## Control

`tools/klipsch_ble.py` (bleak, adapter `hci0`):

- **LE Audio volume still works.** `volume`, `volume set <0-255>`, `up`, `down`, `mute`, and `unmute` use the Volume Control Service. Each write carries the change counter from the state just read. On 2026-11-02 `volume set 194`, the value the bar already had, was accepted. The remote's own volume is `a2`, and that is what `/soundbar` steps.
- **`serve` is the page.** It reads and writes the characteristics in the watch table, prints one JSON line per command, and exits after 90 seconds of silence or when BlueZ reports the disconnect. `e8` is not a command.
- **What is still unnamed.** Power, night, EQ, and `f24` did not get a name from the 2026-11-30 listen, and they are not on the page. A later `watch` is how those get a name. `snapshot` before and after, then `diff`, catches a value that does not notify. `e8` stays unwritten: the Fives client uses that characteristic as factory reset.
- **Power is unknown.** It is not yet known whether the bar's BLE stays up in standby, or whether a write can wake it. The watch with the power press answers both.
- **If the remote goes dead while the host is connected,** disconnect first. Re-pair with the bar on: hold Bluetooth on the remote, then Power, until the backlight blinks. Holding Source on the bar is the Klipsch clear-devices step and drops the remote, so that hold stays unused.

## Still open

The 2026-11-30 `watch` is the table above. The presses were not named one by one, so dialog, play, and next are the best fit and are marked that way on the page. A Connect Plus write capture parsed with `tools/parse_btsnoop.py` would name power, night, and EQ from the phone side. No phone was attached on the 2026-11-02 pass, so `com.klipsch.connectxp` was not pulled. The control logic in that app is in `libapp.so`. The HTTP functions already recovered for the Core 300 are the Wi-Fi path, and they do not apply to this unit.

The bar stays off `tallow-iot`. The link uses the host seed ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#this-host)). The 2026-11-02 fingerprint above was read on the UB500.
