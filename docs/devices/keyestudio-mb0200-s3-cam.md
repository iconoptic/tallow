# Keyestudio MB0200 S3 CAM

ESP32-S3 board with an OV3660 camera, an SD slot, and two USB-C ports. Here it is a node, and `toby-cam-1` is the node that watches the dog. A second board, [`toby-cam-0`](#toby-cam-0), has an ESPHome image compiled and not flashed (the ESPHome tree is archived in `archive/firmware/esphome/`, and the ESPHome commands in this note now run from `archive/tools/`). On 2026-11-02 `cam-flash` wrote a modem-sleep Rust image to that board. On 2026-11-06 `cam-flash` wrote a leaf image to `toby-cam-2` ([ESP-NOW leaf](#esp-now-leaf)). An evening `cam-push` stored a built image on two other cams ([Signed push](#signed-push)). Node design is in [docs/01](../01-bluetooth-server-hardware-and-proxies.md#tallow-nodes). Addresses and ports are in [docs/04](../04-firmware-liberation-and-network-isolation.md#esp32-nodes).

`44:bd:8d:7c:20:c4` was `toby-cam-3`. `tools/mesh.sh cam-yield` marked it external. `cam-flash` and `fleetd` refuse it, and a later learn leaves the row. It is not a station on `tallow-iot`. On 2026-11-11 that chip was the only ESP32-S3 on USB (bus 3, path 5, `303a:1001`). `fpga-eye` holds the CDC interface, so the board has no `/dev/ttyACM`. `cam-flash` was not run, and no settings row was moved.

On 2026-10-28 this unit ran `relay-mb0200`, then `toby-cam-1`. The relay is proven. The cam streams and the panel proxy was checked against it, but its picture is dark and the page is not checked in a browser. After the board was moved, a weak USB supply made it unreachable, and a burst of connects later jammed its web server for minutes. On 2026-10-30 the board held `10.87.0.21` and did not answer ARP for it. The cams page returned 502, and an OTA to that address timed out. On 2026-10-31 it took an esphome-mesh build and crash-looped, and it is still unreachable and not recovered ([Where it is](#where-it-is-2026-10-31)). Results are in [On the board](#on-the-board-2026-10-28), [Power](#power), and [The one-slot jam](#the-one-slot-jam).

## This unit

| Field | Value |
| --- | --- |
| Board | Keyestudio MB0200 S3 CAM |
| Module | ESP32-S3-WROOM-1-N16R8: 16 MB flash, 8 MB octal PSRAM |
| Sensor | OV3660 |
| USB | CH340C UART on one Type-C. Native USB-OTG on the other |
| Chip | ESP32-S3 (QFN56) rev v0.2, 8 MB embedded PSRAM, 40 MHz crystal (esptool) |
| Attached | USB-OTG port. USB `303a:1001` (USB-Serial/JTAG) under ESPHome; `303a:4001` under the earlier project's TinyUSB firmware. `/dev/ttyACM0` at first flash; the number moves, so check `ls /dev/ttyACM*` |
| Wi-Fi MAC | `44:BD:8D:7A:51:60`, on the AP accept list |
| BLE MAC | `44:BD:8D:7A:51:62` |
| Nodes | `node-mb0200`, static `10.87.0.20` (2026-10-28 image name `relay-mb0200`); `toby-cam-1`, static `10.87.0.21`, unreachable on 2026-10-31 |
| ESPHome | 2026.9.1 (`archive/tools/esphome.sh`; archived) |

On 2026-10-28 both nodes passed `config` and `compile`. RAM and flash use: relay 41.3% / 14.3%, cam 44.9% / 15.4% (the cam figure predates the power-save fix below). On 2026-10-31 `toby-cam-1.yaml`, without esphome-mesh, compiled at RAM 45.0%, flash 15.4%. It is not flashed.

## Rust image

`firmware/cam` is crate `tallow-cam` for this board. Target `xtensa-esp32s3-espidf`, ESP-IDF v5.5.5, image `espressif/idf-rust:esp32s3_1.95.0.0`. Nothing is installed on the host.

```bash
tools/mesh.sh cam-build    # release image
tools/mesh.sh cam-size     # size against the OTA slot
tools/mesh.sh cam-image    # write the app image to firmware/cam/target/ota.bin
```

`tools/mesh.sh fmt` formats this crate and `firmware/cam-hal`. `tools/mesh.sh check` runs `cargo fmt --check` on both and, without `--fast`, clippy (`cargo clippy --release -- -D warnings`) and then the build, after the node firmware, so a break here shows there. `check --fast` skips that clippy and that build. The same command covers the mesh, the host daemon, the panel's tests, the cam stream test is archived (`archive/tools/tests/test_cam_stream.py`), and a host test of the push signature ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)). After the cam firmware build, the full check runs `tools/cam_build_scan.py` on the image and the cam's stack budget (`tools/tests/stack_budget.py`, with the chains in `tools/tests/stack_chains_cam.json`). A single build is `cam-build`. `cam-build`, `cam-size`, `cam-image`, `cam-flash`, and the non-fast cam half of `check` go through `run_cam_image`, which calls `need_key` and mounts `firmware/mesh/mesh.key` read-only at `/run/mesh-key`. `fmt` uses `run_cam_plain` and does not need that key or `firmware/cam/secrets.yaml`. The cam-hal fmt check is that same container with the workdir `/cam-hal`. Those steps stop if `firmware/mesh/ota.pub` is missing. The build steps also stop if `firmware/cam/secrets.yaml` is missing. `target/`, `.embuild/`, and `sdkconfig` under `firmware/cam/` are gitignored.

Octal PSRAM at 80 MHz, 16 MB DIO flash at 80 MHz, Bluetooth off. This source is also an ESP-NOW leaf when the access point is on channel 1 ([ESP-NOW leaf](#esp-now-leaf)). The partition table is the ESPHome OTA layout on this board: `app0` and `app1` are each `0x7C0000` bytes. The CPU is 240 MHz. Rollback is enabled in the bootloader, so `cam-flash` passes the bootloader this build produces and erases otadata, so the board boots `app0`, which it just wrote. The 2026-11-06 `cam-flash` wrote the 16384-stack leaf to `toby-cam-2` and left `toby-cam-1` alone. On 2026-11-11 `tools/mesh.sh cam-flash /dev/ttyACM1` wrote the current release image to `toby-cam-0` (`44:bd:8d:7a:51:60`, USB path 11, reserved `10.87.0.21`) and erased otadata. Port 6053 did not accept within 2 minutes, and a later check timed out. The panel row was exterior then ([toby-cam-0](#toby-cam-0)). It is `printer-cam-0` on `/printer` now ([Printer cam](#printer-cam)). The evening push is [Signed push](#signed-push).

`boot` prints free internal heap and free PSRAM on the USB Serial/JTAG port (`boot heap … psram …`). Rollback is armed next, before the station, so a hang below still rolls back. The station joins, then ports `8080` and `6053` bind, then port `3232`. An `accept` thread with an 8 KiB stack polls `8080` and `6053` while the sensor starts, so a stuck `camera init` cannot leave the station unreachable. That thread does not run OTA verify. The OTA socket is already bound, and verify stays on the main task. When the sensor returns, the main task takes the listeners back. If the thread cannot start it prints `accept thread failed`; if it stops it prints `accept thread stopped`; either way the panel ports are bound again. The cam stack-budget chains name the main task. The main-task size and the `main + mesh leaf` chain are under [ESP-NOW leaf](#esp-now-leaf). This accept thread is separate. The camera is esp32-camera 2.1.7 through `firmware/cam-hal` (`tallow-cam-hal`). `Camera::init`, which the station calls, is JPEG 800×600 (SVGA) at quality 12, with two frame buffers in PSRAM. `open` selects that size or VGA. Auto exposure and auto gain stay at the driver default. `Frame::captured_us` is `camera_fb_t.timestamp`, and that struct has no exposure field and no gain field. `firmware/cam/src/bindings.h` is the bindings header. The default `station` feature is this image. The first frame prints `frame WxH jpeg N bytes` once. If the sensor does not start, it prints `camera init failed` and the station stays up.

The station joins `tallow-iot` with WPA2 and takes its address by DHCP, with hostname `tallow-cam-` and the last three MAC bytes. Every cam runs the same image, so the address is the dnsmasq reservation that `cam-flash` writes for that cam's MAC (`printer-cam-0`, `44:bd:8d:7a:51:60`, keeps `10.87.0.21`; the next cam takes the lowest free address in `10.87.0.21`–`49`). Before 2026-11-02 the source was static `10.87.0.21/24`, so a second Rust cam would have claimed the same address. There is no fallback access point. The source calls `esp_wifi_set_ps(WIFI_PS_NONE)` from `stay_awake` after the station starts and after each join. `Link::heard` is `esp_wifi_sta_get_ap_info` returning success. The station image calls `stream::reconnect_now` (`firmware/cam/src/station.rs`): a down netif reconnects at once, and a station that is still up reconnects only after three missed AP records (`MISSES` in `firmware/cam/src/stream.rs`). The evening image does not include that change ([Signed push](#signed-push)). That `cam-flash` did not write this source. At 06:56 UTC on 2026-11-02 `cam-flash` of `/dev/ttyACM0` (USB path 2, MAC `44:bd:8d:7a:51:60`, ESP32-S3) exited success. That MAC is the reservation for `10.87.0.21`. The image on the board is that modem-sleep build. hostapd on `wlp0s20u6` logged the association and a completed WPA handshake at 00:27 local, then `disassociated due to inactivity` at 00:40 local. It has not associated again. `iw` shows no stations. A later `tools/mesh.sh ports` the same day, with no identify, `fleetd`, or flash, printed `/dev/ttyUSB0` `node-0` path `7` USB-MAC `-` and `/dev/ttyACM0` `unknown` path `2` USB-MAC `44:bd:8d:7c:20:c4`. The catalog names `toby-cam-0` as `44:bd:8d:7a:51:60` on path `2`. That ACM chip is `toby-cam-3`, yielded, with an empty path ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)). TCP to `10.87.0.21:8080` and `:6053` has no route. The 2026-11-11 `cam-flash` wrote this source to `toby-cam-0`. Port 6053 still did not accept. The evening push did not reach it ([Signed push](#signed-push)). The SSID and password are the `wifi_ssid` and `wifi_password` keys in gitignored `firmware/cam/secrets.yaml` (moved there from `firmware/esphome/secrets.yaml`; the ESPHome file is archived). The build mounts that one file read-only and fails if it is missing or a value is empty. It does not print them. `firmware/cam/build.rs` also bakes `/run/mesh-key`, 64 hex characters, into the image. A missing key or a bad length fails the build and does not print the key. `firmware/cam/target` stays mode `0700`, because the image holds the Wi-Fi password and the mesh key.

### ESP-NOW leaf

This image speaks ESP-NOW as a leaf on the same keyed mesh as `firmware/mesh/node`, and it stays a station on `tallow-iot`. The picture stays on port `8080`, the panel check on `6053`, and the signed update on `3232`. No mesh frame is written to a socket, and no TCP byte is written to ESP-NOW. There is no video on ESP-NOW and no IP on the mesh. `ap_isolate` is unchanged. Classic `firmware/mesh/node` still associates to nothing and opens no socket. Frame version and the parent rule are in [docs/01](../01-bluetooth-server-hardware-and-proxies.md#camera-leaves).

`firmware/cam/src/mesh_link.rs` calls `Mesh::set_leaf`. Beacon byte 7 bit 0 is `LEAF` (`0x01`), so `usable` never selects this camera as a parent. The camera still chooses its own parent and unicasts its own frames. It never calls `host_heartbeat` and is never the root. `Mesh::receive` still rebroadcasts flooded Command and Watch frames. The event callback keeps an OTA down aimed at this camera and ignores the Classic paging list and mesh GATT. `firmware/cam/src/ota.rs` runs `ota::Receiver` sized for `CAM_SLOT` (`0x7C0000`). That write shares the inactive slot with TCP port 3232. A TCP push already in progress refuses a new mesh image before any flash write. Port 3232 still takes a signed image. A stored mesh image reboots once the result can leave: `MeshLeaf::tx_idle` (nothing in flight and nothing queued), at least 200 ms after the result (`RESTART_MIN_MS`) and at most 2 s (`RESTART_MAX_MS`). Stats and an Identity frame go up every 10 s (`STATS_MS`). The first of them is one second after the mesh starts. There are no Report frames. The camera has no BLE scanner, and `CONFIG_BT_ENABLED` stays off in `firmware/cam/sdkconfig.defaults`. Modem sleep stays off (`WIFI_PS_NONE` in `firmware/cam/src/net.rs`). The mesh id is the station MAC, little-endian bytes 2–5, the same as a classic node.

`firmware/cam/src/radio.rs` is the ESP-NOW seam. It calls `esp_now_*` directly. Peers are `encrypt: false` and `channel: 0`. It does not call `esp_wifi_set_channel`: the station is already associated, and that call would pull it off the access point. The main loop calls `note_link` every pass. ESP-NOW comes up only when `esp_wifi_sta_get_ap_info` reports primary channel 1 (`tallow_mesh_core::mesh::CHANNEL`). Any other channel, or no access-point record, logs `mesh channel mismatch` once and leaves ESP-NOW down. MJPEG still runs. A reconnect is checked the same way. Classic nodes stay compiled for channel 1 and set that channel themselves. `sudo ./tools/setup_iot_ap.sh pin-channel 1` has not been run ([docs/04](../04-firmware-liberation-and-network-isolation.md#mesh-nodes)).

On 2026-11-06 around 01:58 UTC `./tools/mesh.sh cam-flash /dev/ttyACM0` wrote the previous leaf image to `toby-cam-2` (`b8:1f:3f:ab:c5:60`, reserved `10.87.0.24`) and erased otadata, so that image does not roll back. That image's main-task stack is 16384. The first `note_link` on channel 1 builds `Mesh` on the main task. Measured ELF frames are main 7888, `MeshLeaf::note_link` 6352, and `Mesh::new` 5808, which is 20048 together. That overflowed 16384 and the board reboot-looped. The station associates for a few seconds and the connected time resets. Port 6053 does not accept. `toby-cam-1` (`10.87.0.23`, `44:bd:8d:7a:50:cc`) was left alone and was still answering 6053.

`firmware/cam/sdkconfig.defaults` sets `CONFIG_ESP_MAIN_TASK_STACK_SIZE` to 24576. Wi-Fi buffers stay on PSRAM. This stack is internal RAM. The cam stack-budget margin is 4096, so 24576 is the size that still leaves that margin (432 bytes spare). `tools/tests/stack_chains_cam.json` names the chain `main + mesh leaf` (`tallow_cam4main`, `9note_link`, `4Mesh3new`), beside `main + ota verify` and `main + ota result`. After `tools/mesh.sh cam-build`, `python3 tools/tests/stack_budget.py firmware/cam/target/xtensa-esp32s3-espidf/release/tallow-cam --chains tools/tests/stack_chains_cam.json` printed ok for all three chains, including `main + mesh leaf: 20048 + 4096 margin of 24576 (432 spare)`. The generated `sdkconfig` defines `CONFIG_ESP_MAIN_TASK_STACK_SIZE` 24576. That image is built. On 2026-11-11 `cam-flash` wrote it to `toby-cam-0` ([toby-cam-0](#toby-cam-0)). It has not been written to `toby-cam-2`.

Classic mesh boards still run `0xA1`. No classic board has been flashed with `0xA8`, `0xA9`, `0xAA`, or `0xAB`. `0xAB` will not speak to `0xA1`, `0xA9`, or `0xAA`. The first trial is a spare camera plus every classic board together. Never `toby-cam-1`.

Port `8080` serves one MJPEG client. A connection is served only when its request line starts with `GET ` and its headers end within 8 KB and 3 s; any other request is dropped with no stream. The response is `multipart/x-mixed-replace` with a `Content-Length` on each part and no chunked transfer, which is what the panel's `dial` and `frames` already parse. Port `6053` accepts a TCP connection and closes it. That is the panel's status check. It does not speak the ESPHome API.

`archive/tools/tests/cam_stream_check.py` counts frames for 10 s through the panel's `dial` and `frames`. It allows only `10.87.0.23`, checked as text before any socket, and refuses `10.87.0.21`. It has not been run. `printer-cam-0`'s Rust image takes `10.87.0.21` by DHCP, so this checker does not accept that address. `tools/mesh.sh cam-frame` prints one multipart sample built on the host from `firmware/cam/src/stream.rs`. It opens no socket.

Port `3232` takes one signed image. The header is 105 bytes: a big-endian size, a product byte (`2`, the cam), a little-endian version, the 32-byte SHA-256, and a 64-byte Ed25519 signature over the product, version, and digest. Each refusal happens before `esp_ota_begin` and before any image byte is written: a size of zero or past the `0x7C0000` slot, another product, a version below the floor (the highest version this board has confirmed; an equal version is a retry), and a bad signature. The body is hashed while it is written. The next boot partition changes only when that hash is the signed digest. The cam answers with one result byte, `0` for ok, then reboots into the stored image. The public key is `firmware/mesh/ota.pub`, baked at build time. The product byte stays `2`. The seed is not in the image. A build mounts `firmware/mesh/core`, `ota.pub`, and `mesh.key` at `/run/mesh-key`. It does not mount the rest of `firmware/mesh/`. `fmt` does not mount the key.

The running image marks itself valid once, after 5 minutes of continuous Wi-Fi and a frame captured in the last 5 s, and only if the running slot is pending verify. Wi-Fi down clears that timer. The gap is a wrapping subtraction. A pending image still unmarked after 15 minutes rolls back, which also covers a hang.

### Signed push

```bash
tools/mesh.sh ota-sign <image> cam <version>
tools/mesh.sh cam-push <cam address> <image>
```

`ota-sign` mounts `/tmp` as `--tmpfs /tmp:mode=1777`. Podman 5.8.7 on this machine rejects `uid=` and `gid=` on a tmpfs, so those options are gone. The script still sets `umask 077`, and the DER copy of the key dies with the container. `ota.key` is not printed.

`cam-push` allows only an address that `secrets/iot-ap/reservations` holds for the Wi-Fi MAC of an `esp32s3-cam` row in `firmware/mesh/devices.jsonl`. `tools/mesh.sh fleet` lists those addresses. `cam` and `cam0` sign the same product. It reads the sibling `.sig` from `ota-sign`, which must be 69 bytes, and does not read `ota.key`. `tools/cam_push_send.py` repeats the checks before it opens a socket: the address, the signed product, and an image that is neither empty nor past the `0x7C0000` slot. It waits for the cam's result byte and exits non-zero on anything but ok.

On 2026-11-02 in the evening (about 02:28 UTC on 2026-11-03) `cam-image` wrote `firmware/cam/target/ota.bin` (1,085,168 bytes, 13.35% of the slot) from the already-built `tallow-cam` elf, which is newer than `firmware/cam/src/net.rs`. `ota-sign` signed that file as product `cam0`, version 1. The signature file is 69 bytes.

`cam-push` to `10.87.0.24` (`toby-cam-2`, `b8:1f:3f:ab:c5:60`) and `10.87.0.25` (`toby-cam-3`, `44:bd:8d:7c:20:c4`) both returned ok: stored, and the cam is rebooting. Seconds later both accepted TCP 6053 and 3232 again. The five-minute valid mark and the 15-minute rollback have not been watched. The stored image was built before `reconnect_now` ([Rust image](#rust-image)). That change has not been flashed or pushed.

`10.87.0.21` (`toby-cam-0`) did not accept 3232, 6053, or 8080. It was not pushed. `toby-cam-1` (`10.87.0.23`) was not contacted.

Mesh nodes were not updated. They still run frame version `0xA1`. The mesh OTA receiver is in the `0xAB` source and has not been flashed, so `daemon ota` was not run and no serial port was opened ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#source-ahead-of-the-boards-frame-version-0xa9)). The 16384-stack leaf is on `toby-cam-2`. The 24576 image has not been flashed ([ESP-NOW leaf](#esp-now-leaf)).

```bash
tools/mesh.sh cam-flash /dev/ttyACM0    # hold BOOT, tap RST first; any ESP32-S3, named by its MAC
tools/mesh.sh cam-yield <mac>           # mark that MAC external; cam-flash refuses it, and learn leaves the row
tools/mesh.sh cam-backup /dev/ttyACM0   # same port guard
tools/fleetd.sh                         # cam-flash for each S3 after the chip read; hold BOOT, tap RST; a yielded MAC is refused
tools/mesh.sh fleet                     # which cams are current, their addresses, and port 6053
```

As of 2026-11-02 (later the same night) the rules below are replaced. Every ESP32-S3 is a cam. A chip new to the catalog is learned as the next `toby-cam-N` with `flash_ok` true, and `fleetd` flashes it. `cam-flash` refuses a yielded MAC from the USB serial before it reads the chip. It also refuses a CP2102 port (a mesh node's bridge), or a CH340 path whose last read was a classic ESP32. It then reads the chip with esptool `flash-id`, refuses anything but an ESP32-S3, records the chip by MAC, and reserves that cam's address, or the lowest free one in `10.87.0.21`–`49`, before the two `allow` calls and the write. A reservation already on file skips `sudo`. A failed reserve stops before the write. The USB path is not the cam. A second S3 is named `toby-cam-1`, the same name as the ESPHome board on the wall, which has no catalog row: attached while `fleetd` runs, that board would be learned and flashed like any other S3. `fleetd` journal lines carry the cam's `wifi_mac`. On the same night the AP had seen `44:bd:8d:7a:50:cc` associate (an earlier Rust image with static `10.87.0.23`), and `cam-flash` had refused `b8:1f:3f:ab:c5:60` on `/dev/ttyACM0` as "not toby-cam-0". The catalog now names `44:bd:8d:7a:50:cc` as `toby-cam-1` and `b8:1f:3f:ab:c5:60` as `toby-cam-2` ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)). The two paragraphs that follow describe the earlier one-cam rules.

`tools/fleetd.sh` calls `cam-flash` for the port whose USB serial MAC is `toby-cam-0`, including when that cable is on another path. A USB serial MAC that is not that row is refused and is not flashed as `toby-cam-0`. The first ESP32-S3 fills `toby-cam-0` only while that row's Wi-Fi MAC is empty or `unknown`. The files then named `toby-cam-0` on USB path `2` with Wi-Fi MAC `44:bd:8d:7a:51:60`. Hold BOOT and tap RST first. Once that MAC is real, a later S3 is stored as `cam-N` with `flash_ok` false, the old path is released, and it is not flashed. `push_ok` stays false, and `fleetd` does not call `cam-push`. The learner does not use the name `toby-cam-1`. The learn rules, the poll, and the failure logs are in [docs/01](../01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh).

`cam-flash` and `cam-backup` admit the port with the USB-serial lookup ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)). A colon MAC that matches `toby-cam-0` is that board even on another path. A different USB MAC is not `toby-cam-0`. `cam-flash` then reads the chip MAC with esptool before it writes, and refuses the port on the same rule as mesh `flash` ([board note](esp32-devkit.md#flash)): the `wifi_mac` cell for that USB path is a different address. An empty cell or `unknown` accepts the chip. `toby-cam-0`'s cell is `44:bd:8d:7a:51:60`. It then runs `sudo tools/setup_iot_ap.sh allow` with that station MAC, because the cam joins `tallow-iot`, and again with the Bluetooth address: the base MAC plus 2, the same `bt_mac` mesh `flash` computes. Both calls happen before it writes. `cam-backup` writes `data/firmware-backups/` at mode `0600` in a `0700` directory and refuses to overwrite, the same writer as `backup` ([board note](esp32-devkit.md#back-up)). The cam image holds the Wi-Fi password, and an image from this source also holds the mesh key, so the file stays private. `cam-backup` has not been run. On 2026-11-02 `cam-flash` of `/dev/ttyACM0` exited success; the image it wrote is the modem-sleep build. The 2026-11-06 leaf write is under [ESP-NOW leaf](#esp-now-leaf).

On 2026-10-31 `tools/mesh.sh cam-size` printed `App/part. size: 464,400/8,126,464 bytes, 5.71%`, with the camera driver in and before this network. Before the driver the image was 367,392 bytes (4.52%). On 2026-11-01 `tools/mesh.sh cam-size` printed `App/part. size: 1,071,264/8,126,464 bytes, 13.18%`, with Wi-Fi, the stream, and signed OTA in. `strings` on that image printed `no default credential`. That print is from before the 2026-11-02 flash. On 2026-11-02 in the evening `cam-image` wrote 1,085,168 bytes, 13.35% of the slot ([Signed push](#signed-push)). The 2026-11-06 USB `cam-flash` wrote the 16384-stack leaf to `toby-cam-2`. The 24576 image has not been flashed ([ESP-NOW leaf](#esp-now-leaf)).

## Pins

Source: the vendor page in `references/vendor/hardware/keyestudio-MB0200-S3-CAM.md`. It matches esp32-camera's `BOARD_ESP32S3_GOOUUU`. `BOARD_ESP32S3_WROOM` is the wrong pick: its PWDN on IO38 is the SD card's CMD on this board.

| Camera | GPIO |
| --- | --- |
| SIOD (SDA) | 4 |
| SIOC (SCL) | 5 |
| XCLK | 15, 20 MHz |
| Y2..Y9 | 11, 9, 8, 10, 12, 18, 17, 16 |
| VSYNC | 6 |
| HREF | 7 |
| PCLK | 13 |
| PWDN, RESET | none |

The SD card uses IO38 (CMD), IO39 (CLK), and IO40 (D0). The configs do not use it.

`packages/dogcam.yaml` serves 800x600 MJPEG, JPEG quality 12, at most 10 fps and 0.1 fps idle, on port `8080`. Wi-Fi power save stays at ESPHome's default, which compiled to `light` on 2026-10-31 ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#tallow-nodes)).

## First flash

Bring up `tallow-iot` first ([docs/04](../04-firmware-liberation-and-network-isolation.md#host-access-point)). This is the ESPHome first flash of 2026-10-28, kept as the record. The tooling is archived, so run the commands from `archive/tools/` (`archive/tools/esphome.sh`, `archive/tools/node_check.py`); nothing wires them into the tree. Then:

```bash
archive/tools/esphome.sh secrets
ESPHOME_DEVICE=/dev/ttyACM0 archive/tools/esphome.sh mac
sudo ./tools/setup_iot_ap.sh allow <mac>
ESPHOME_DEVICE=/dev/ttyACM0 archive/tools/esphome.sh run node-mb0200.yaml --device /dev/ttyACM0
.venv/bin/python archive/tools/node_check.py --address 10.87.0.20
archive/tools/esphome.sh run toby-cam-1.yaml --device 10.87.0.20
curl -s -o /dev/null -m 5 -w '%{content_type}\n' http://10.87.0.21:8080/
```

`secrets` writes `archive/firmware/esphome/secrets.yaml` (mode `0600`) from `secrets/iot-ap/` and a fresh API key. If the file exists, the command stops. The API key is the OTA key for every node. `node_check.py` needs `aioesphomeapi`, which is no longer in `tools/requirements.txt`.

The bare node goes first, over USB, and proves the base. The same board then becomes `toby-cam-1` over the air. That upload has to name the bare node's address, because `toby-cam-1.yaml` points at `10.87.0.21` and the board is still at `10.87.0.20`. Later cam updates were `archive/tools/esphome.sh run toby-cam-1.yaml`, which dials `10.87.0.21`. On 2026-10-30 that dial timed out ([Where it is](#where-it-is-2026-10-30)). The curl line prints `multipart/x-mixed-replace;boundary=…`.

The 2026-10-28 serial flash was `relay-mb0200.yaml`, the earlier name of `node-mb0200.yaml`. It came up at `10.87.0.20`, and the cam OTA then came up at `10.87.0.21`.

The board may need download mode for the first flash: hold BOOT, tap RST. `ESPHOME_DEVICE` passes the port into the container. `/dev/ttyACM0` is `root:dialout 0660` and the user is not in `dialout`; the wrapper adds the port's group to the container, so it opens read-write there. The serial flash of `relay-mb0200.yaml` through the wrapper worked on 2026-10-28.

Rollback covers only a build that fails before the 60 s safe-mode mark. ESPHome 2026.9.1 has `enable_ota_rollback` on by default, so the bootloader then boots the previous image, at the previous image's address. The first cam build (Wi-Fi power save off) never joined Wi-Fi and came back as `relay-mb0200` at `10.87.0.20`. If a new build is not at its address, try the old one. A build that fails after the mark stays on the board. An esphome-mesh build did that ([Where it is](#where-it-is-2026-10-31)).

### Native USB resets into download mode

Under ESPHome the OTG port is USB-Serial/JTAG (`303a:1001`). An RTS hard reset leaves the S3 in ROM download mode. Opening the port from the host does the same: `esphome logs --device /dev/ttyACM0` and plain serial readers both do it. The boot log shows `rst:0x15 (USB_UART_CHIP_RESET),boot:0x2 (DOWNLOAD(USB/UART0))` and `waiting for download`, and the node drops off `tallow-iot`.

`archive/tools/esphome.sh mac` passes esptool `--after watchdog-reset` for this reason. Recovery that worked on 2026-10-28: esptool `--after watchdog-reset chip-id` from the wrapper's image. `ESPHOME_DEVICE=/dev/ttyACM0 archive/tools/esphome.sh mac` runs the same reset; it now runs `flash-id`, which also prints chip and flash size. A physical RST also works, with nothing holding the port open.

Read logs over the network, not this port:

```bash
archive/tools/esphome.sh logs toby-cam-1.yaml
```

## On the board (2026-10-28)

| Step | Result |
| --- | --- |
| Serial `run relay-mb0200.yaml` through the wrapper | Flashed. Joined at `10.87.0.20` |
| `relay_check.py --address 10.87.0.20` | `relay-mb0200`, ESPHome 2026.9.1. Proxy flags PASSIVE_SCAN, ACTIVE_CONNECTIONS, REMOTE_CACHING, PAIRING, CACHE_CLEARING, RAW_ADVERTISEMENTS, FEATURE_STATE_AND_MODE, CONNECTION_PARAMS_SETTING. 17 BLE addresses in 15 s. H7020 `C5:38:30:33:3E:4A` not heard from where the board sat |
| `run toby-cam-1.yaml --device 10.87.0.20` | Encrypted OTA, about 6–8 s. Up at `10.87.0.21` about 10 s later; stayed up |
| `relay_check.py --address 10.87.0.21` | `toby-cam-1`. Proxy flags PASSIVE_SCAN, RAW_ADVERTISEMENTS, FEATURE_STATE_AND_MODE: scan-only, as designed; GATT belongs to the dedicated nodes ([esp32-devkit.md](esp32-devkit.md)). 9 BLE addresses in 10 s. On 2026-10-30: 13 in 10 s, H7020 not heard, Wi-Fi signal not reported (this build predates the node package's `wifi_signal` sensor). The later OTA of that package timed out ([Where it is](#where-it-is-2026-10-30)) |
| `curl http://10.87.0.21:8080/` from the host | 200, `multipart/x-mixed-replace;boundary=123456789000000000000987654321`. About 7 frames/s of 800x600 JPEG, about 10.6 KB each (around 23:00; about 2.5 to 3 fps by 23:30, see [below](#checked-on-the-real-cam-2026-10-28-before-2333-mdt)) |

Proven: the standalone relay, encrypted OTA, and the cam's sensor init and pins (well-formed 800x600 frames).

Not proven:

- Picture content. Frames were black at about 23:10 local, still black 8 s into a stream. By 23:30 they were very dark with faint shapes, so the lens is not covered; the room is dark. Not tuned ([checked on the real cam](#checked-on-the-real-cam-2026-10-28-before-2333-mdt)).
- The `/cams` page in a real browser. The proxy and routes were checked against this cam; the page was not.
- The H7020 heard through any node.

## Cams page

The panel at `/` is a menu (`app/menu_page.html`): Lights at `/lights`, Cync at `/cync` ([device note](cync-bulb.md)), the Flexus bar at `/soundbar` ([device note](klipsch-flexus-core-100.md#panel)), Labels at `/labels` ([PT-D600](brother-pt-d600.md)), the cameras app at `/cams`, Exterior at `/exterior`, Printer at `/printer`, Slice at `/slice` ([guide](../../printer/ender3/slicer.md)), Devices at `/devices`, Traffic at `/traffic` ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#traffic-log)), Agent at `/agent` ([govee-h7020.md](govee-h7020.md#agent-page)), Radio at `/sdr` ([RTL-SDR](hermes-1-rtl-sdr.md)), and Settings at `/settings`. The cameras tile, the `/cams` heading, and that page's title are the inventory `title`. The Exterior tile and the `/exterior` heading are the word Exterior. `/exterior` is the same viewer as `/cams`. It shows only rows with `"place": "exterior"`, and `/cams` shows the rest. Neither page records anything. The inventory is `data/panel/cams.json` (`data/panel-preview/cams.json` under `--preview`, or `cams.json` in the `--data-dir` of a preview). `data/` is gitignored local state, so the file is not part of the repo. On 2026-10-28 it held one cam and no title. The running inventory now has a title, and the preview inventory does too. After `tools/mesh.sh cams` on 2026-11-02 the file is:

```json
{"title": "Toby", "cams": [{"id": "toby-cam-0", "name": "Cam 1", "address": "10.87.0.21"}]}
```

That address is the reservation for `44:bd:8d:7a:51:60`, and the static address in `toby-cam-1.yaml`. The row was already on the page. Port 6053 did not accept, so this was not a new cam, and no picture is showing ([Catalog sync](#catalog-sync)). On 2026-10-31 the board was not answering at `10.87.0.21` ([Where it is](#where-it-is-2026-10-31)).

`title` is optional, 1 to 40 characters. Omit it, or leave the file missing, and the name is `Cameras` (`DEFAULT_TITLE` in the original `archive/app/cams.py`; the Rust panel is `host/tallowd/src/panel/`). `id` is a lowercase slug and must be unique. `name` is 1 to 40 characters. `rotation` is optional and is 0, 90, 180, or 270. Omit it when 0. The cameras page turns the picture; the camera firmware is unchanged ([The page](#the-page)). `place` is optional and is `exterior` or `printer`. Omit it for a cam on `/cams`. `"place": "exterior"` puts that cam on `/exterior` and in the Exterior list on Settings, and leaves it off `/cams`. `"place": "printer"` does the same for `/printer` (heading Printer, the same viewer) and the Printer list on Settings. Any other value is refused (`place is exterior or printer`). A host that runs a binary from before 2026-11-19 refuses `printer`, and a panel that starts on it stops with `Cams unreadable`, so deploy the panel before a row gets that place ([Printer cam](#printer-cam)). Unknown fields are refused. `address` must be a node in `10.87.0.0/24`, not `.0`, `.1`, or `.255`, so the panel cannot be pointed anywhere else. The one exception is `"via": "crowsnest"`, a USB webcam on the printer's Pi ([Printer](creality-ender3-v422.md#printer-cam)): its address must be `192.168.x.x`, and the port and path are fixed, so an entry still cannot reach an arbitrary host or URL. Settings keeps `via` when it saves. Settings edits the list. Catalog sync writes the same file ([Catalog sync](#catalog-sync)). A direct edit of the file is still picked up when the file changes.

### Catalog sync

`tools/sync_panel_cams.py` reads `firmware/mesh/devices.jsonl` and `secrets/iot-ap/reservations`. An `esp32s3-cam` row with a real Wi-Fi MAC and a reservation is a cam. Mesh rows are not. It opens that address on TCP port 6053, the panel status port, with a 0.4 s timeout.

A cam whose port accepts is added to `data/panel/cams.json` when that id and that address are both absent. A new row has no `place`, so it shows on `/cams` until Settings marks it. A row already using that address takes the catalog id and keeps its display name, `rotation`, and `place`. A cam that does not answer is not added. The title and rows at other addresses stay. The write is a temp file renamed into place. No change means the file is not rewritten, so the panel does not reload.

`tools/mesh.sh cams` runs that script with `--verbose` and prints the contact line. `tools/fleetd.sh` runs it at the end of every poll, without `--verbose`, and logs only when the page changes or the script fails. A sync failure does not stop a flash. Neither command opens a serial port.

On 2026-11-02 `tools/mesh.sh cams` printed `contact toby-cam-0 10.87.0.21: no answer` and `toby-cam-1 at 10.87.0.21 is toby-cam-0`. The file now has title Toby and one cam: id `toby-cam-0`, name `Cam 1`, address `10.87.0.21`. The cam was not added as a new row, because port 6053 did not accept. The reservation for `44:bd:8d:7a:51:60` is still `10.87.0.21`. No identify, `fleetd`, or flash was run for this. No picture is showing.

Later on 2026-11-02 the second cam (`44:bd:8d:7a:50:cc`, `toby-cam-1`) was running the DHCP image: dnsmasq logged `DHCPACK 10.87.0.23 … tallow-cam-7a50cc` and port 6053 accepted, but the page still listed one cam, because nothing had run the sync (`fleetd` was not running). `tools/mesh.sh cams` then added `toby-cam-1` at `10.87.0.23`. `tools/mesh.sh cam-flash` calls `wait_cam_on_panel` after the write. It tries 24 times, 5 s apart. `cam_status_up` opens TCP to that address on port 6053 with a 1.5 s timeout. An address already in `data/panel/cams.json` is not success. A failed `tools/sync_panel_cams.py` does not return success: `set -e` stops the script before the success line. The wait returns 0 only after that accept and a successful sync, and prints `<address> is on the panel page (data/panel/cams.json).` If 6053 never accepts, it prints `<address> did not answer on 6053 within 2 minutes. When it joins, run: tools/mesh.sh cams` and returns 1. A cam that is powered off or on the wrong network (`toby-cam-0` at `10.87.0.21`, silent since 00:40) is not added.

`python3 -m unittest tools/tests/test_sync_panel_cams.py` is 9 tests, OK. They open no socket. `tools/mesh.sh check` lists that file with the other host-tool unit tests ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)).

### Inventory reload

The panel re-reads `cams.json` whenever its mtime changes. Adding, renaming, or removing a cam needs no restart. A bad edit (not JSON, bad id, bad name, address outside the net, unknown field, bad rotation, bad place, duplicate id, bad title) keeps the last good list and title, and the page shows `cams.json is not read: <why>`. At startup an invalid file still stops the panel with `Cams unreadable`; a missing file means no cams, named Cameras. Startup prints `Cams N from <path>, re-read when it changes`.

### Settings

`/settings` is `app/settings_page.html`, styled with `app/panel.css`. The cameras form sets the app name and one row per camera (id, name, address, and a Rotation control of 0, 90, 180, or 270 degrees). Rotation is display-only. Up and Down set the order on the cams page. Add a camera appends a row on that list. A second list, Exterior, is the cams on `/exterior`, and a third, Printer, is the cams on `/printer`. Add an exterior camera and Add a printer camera append to their lists, and Up and Down stay inside a list. Save sends `PUT /api/settings/cameras` with `{"title", "cams"}`, both lists as one array. An exterior row includes `"place": "exterior"` and a printer row `"place": "printer"`. A cameras-page row omits `place`. Removing a row from one list does not remove a row from the other.

`GET /api/settings/cameras` returns `{"title", "cams": [{id, name, address}], "error"}`, and includes `rotation` on a cam when it is set and `place` when it is `exterior` or `printer`. That is the browser call that includes addresses. `GET /api/cams` includes `rotation` when it is set and `place` when it is `exterior` or `printer`, and still omits the address. The stored file omits `rotation` when it is 0 and omits `place` unless it is `exterior`.

PUT uses the same checks as load, then replaces the file in `save_inventory`: a temporary file next to `cams.json`, then a rename. A rejected document is 400 and the file stays as it was. The message starts with `cameras:` and names no path on the server, because it answers a browser. A missing title is stored as `Cameras`.

The same page has Log out. `POST /logout` clears the `tallow_panel` cookie and redirects to `/login`. It does not change the password. The cookie header, and that logout runs without a cookie, are in [govee-h7020.md](govee-h7020.md#lan-page). The password stays one line in `secrets/panel/password`.

### One connection per cam

ESPHome's `esp32_camera_web_server` is a single-slot server: `max_open_sockets = 1`, `backlog_conn = 2`, LRU purge on, and its stream handler blocks the one httpd task until a send fails. The cam serves one connection at a time. A second client waits in the TCP backlog until the first leaves. A panel where each screen dialed the cam, "two viewers per cam", was wrong for this hardware. A burst of connects and drops can also wedge it for minutes ([The one-slot jam](#the-one-slot-jam)).

So the panel dials once per cam and shares it, and is gentle about it (`Hub` and `Hubs` in the original `archive/app/cams.py`):

- The first viewer dials `http://<cam>:8080/`. The panel parses the cam's multipart stream by `Content-Length` and hands each frame to every viewer's own queue. A slow viewer skips frames; it does not hold the others back. There is no chunked-transfer support; the cam does not chunk.
- Linger: after the last viewer leaves, the panel keeps the cam connection `LINGER_S = 10` s, then closes it and the cam stops sending. A tab switch, reload, or Stop then Watch inside that time reuses the connection. Frames are discarded meanwhile; nothing is stored. A viewer who joins while the socket is closing waits for it to close, then dials again. A hub with a live or lingering connection is never pruned from the list.
- Cooling-off: after a failed dial the panel does not dial that cam again for 3, 6, 12, 24, then 30 s (`COOLDOWN_S`); a successful dial resets it. During it a viewer gets 502 at once (`cooling off for N s` in the panel log) and the cam is not touched.
- Dial patience: connect `CONNECT_TIMEOUT = 5` s, response headers `HEADER_TIMEOUT = 10` s. A dial cancelled mid-way closes its socket, so it leaves no request in the cam's queue.
- The panel re-emits its own stream: `multipart/x-mixed-replace; boundary=tallow`, each part `image/jpeg` with its `Content-Length`, `cache-control: no-store`.
- At most `VIEWERS_MAX = 8` screens per cam; the ninth gets 429 `cam busy`. A cam that fails to answer, or answers without MJPEG, is 502 `The cam is not answering.` An unknown id is 404.
- Nothing is recorded or written to disk.

### Routes

| Route | Returns |
| --- | --- |
| `GET /api/cams` | `{"cams": [{id, name}], "error": null or string}`. Addresses are omitted. `rotation` is included when set. `place` is `exterior` when set |
| `GET /api/cams/status` | `{id: {"online": bool, "viewers": n}}`. `online` is a TCP connect (1.5 s) to the node's API port `6053` (`NODE_PORT`), never the camera port `8080`; a cam with viewers is reported online without being asked. So `online` can be true while the stream is wedged |
| `GET /cams/{id}/stream` | The shared multipart stream |
| `GET /exterior` | The Exterior page. Same viewer as `/cams`, heading Exterior, rows with `place` `exterior` only |
| `GET /printer` | The Printer page. Same viewer, heading Printer, rows with `place` `printer` only |
| `GET /api/settings/cameras` | `{"title", "cams": [{id, name, address}], "error"}`. `rotation` is included when set. `place` is included when `exterior` |
| `PUT /api/settings/cameras` | The same document after the file is replaced. A bad value, including a bad rotation or a bad place, is 400 and leaves the file unchanged |
| `POST /logout` | Clears `tallow_panel` and redirects to `/login` |

`GET /api/cams`, `GET /api/cams/status`, `GET /cams/{id}/stream`, and `GET` and `PUT /api/settings/cameras` answer 401 `{"detail":"login"}` without the cookie. Page redirects, `GET /panel.css`, `GET /`, and the cookie header are in [govee-h7020.md](govee-h7020.md#lan-page). The agent socket answers 404 for `GET /lights`, `GET /cams`, `GET /exterior`, `GET /printer`, `GET /settings`, `GET /devices`, `GET /traffic`, `GET /ota`, `GET /api/ota`, `POST /api/ota`, `GET /agent`, `GET /agent/pty`, `GET /soundbar`, `GET /api/soundbar`, `POST /api/soundbar`, `GET /labels`, `GET /api/labels`, `POST /api/labels`, `GET /panel.css`, the cam routes, `GET` and `PUT /api/settings/cameras`, `POST /logout`, `GET /api/traffic`, `POST /api/traffic/layout`, `POST /api/traffic/clear`, `GET /vendor/vis-timeline.js`, `GET /vendor/vis-timeline.css`, `GET /agent/logs`, `GET /agent/stats`, `GET /vendor/xterm.mjs`, `GET /vendor/xterm.css`, `GET /vendor/xterm-addon-fit.mjs`, `GET /vendor/xterm-addon-webgl.mjs`, `GET /vendor/jetbrains-mono-400.woff2`, and `GET /vendor/jetbrains-mono-700.woff2`. The house LAN answers that same 404 for `GET /api/traffic/live`, `GET /api/traffic/hour`, `GET /api/traffic/day`, `GET /api/traffic/week`, and `POST /api/traffic/alias`. On the socket those four GETs and that POST need the `traffic` scope ([govee-h7020.md](govee-h7020.md#agent-socket)). The 404 body, `POST /login`, socket `GET /`, and `GET /api/manifest` are in that section. None of those page and cam routes, and none of the traffic summaries or the alias lookup, are on the H7020 manifest.

### The page

`app/cams_page.html` with `app/panel.css` is `/cams`, `/exterior`, and `/printer`: a grid, one column on a phone and up to 72rem wide, built for any number of cams. `data-place` is empty on `/cams`, `exterior` on `/exterior`, and `printer` on `/printer`. The script keeps a cam only when its `place` (empty when absent) equals that word. Each tile has the name, a status dot and text (Checking, Ready, Offline, Connecting, Live mm:ss), a Watch or Stop button (disabled while the cam is offline), and a 4:3 screen. A rotation of 90, 180, or 270 adds the class `rot-90`, `rot-180`, or `rot-270` on the picture. 0 adds none. `rot-90` and `rot-270` also scale to 0.75 so the turned picture stays inside the screen.

- Tap a live picture to fill the screen. Esc or another tap returns; Enter and Space work on the focused screen.
- The page does not give up. While a tile is watching, a dropped or refused stream is retried after 2, 4, 8, 15, then 30 s, repeating at 30 s. The tile says "The cam is not answering. Trying again in N s." The first frame clears that and resets the pauses. Stop ends it.
- A finished multipart response gives the browser no error event. So a tile that is live while the panel reports 0 viewers is treated as a stream that silently ended, and starts the same retry cycle.
- Watch all and Stop all appear with 2 or more cams. Watch all skips offline cams.
- While the tab is visible, the page re-reads the list and status every 5 s if any tile is watching, every 20 s otherwise, so file edits appear without a reload.
- Switching away from the tab stops every stream. Coming back resumes the ones that were on.
- With no cams it says to add one in Settings. A catalog cam that answers on port 6053 is added by [Catalog sync](#catalog-sync) as well. The page says nothing is saved.

### Tests

`archive/tools/tests/test_cams.py` (archived with the Python panel; no longer run) covered the shared feed (two screens on one cam connection under both ASGI disconnect paths, leave and rejoin, the cap, the 502s, `Book` reload and bad edits, the drop-oldest queue), status asking the node port and never the camera port, recovery when a cam hangs up mid-stream or goes quiet, and gentleness: linger reuse and hang-up, a lingering hub not pruned, the cooling-off schedule with no dial during it, and a cancelled dial closing its socket. It also covers the optional title, `save_inventory`, settings auth, addresses hidden on `GET /api/cams` and returned by the settings API, and logout clearing the cookie. `tools/tests/test_cams_page.py` runs `tools/tests/cams_page_harness.js` in node against a fake DOM and is skipped when node is absent. Its 19 checks walk watch, live, enlarge, drop and endless retry with pauses capped at 30 s, a silently ended stream, the 5 s status poll, Stop during retry, a second cam, watch all, tab away and back, a removed cam and a bad edit, the empty state, and the split that leaves an exterior cam off `/cams` and shows it on `/exterior`. The harness failed on deliberately broken copies of the page.

### Checked on the real cam (2026-10-28, before 23:33 MDT)

A throwaway panel on `127.0.0.1` with its own test password and the real `cams.json`: `/api/cams` and `/api/cams/status` were correct. Two simultaneous screens both got 200, `multipart/x-mixed-replace; boundary=tallow`, and frames. Status showed `viewers: 2` while both watched and 0 after both left, so the cam was released.

Frame rate that hour was about 2.5 to 3 fps, through the panel and with raw curl straight to the cam. Earlier that night it was 7 to 9 fps. The Wi-Fi link is fine (-34 dBm, 72 Mbit/s). The latest frame was no longer pure black but very dark, with faint shapes. The likely cause is a dark room: auto-exposure lengthens exposure and the frame rate drops. Exposure and gain are not tuned (ESPHome's default `agc_gain_ceiling` is `2X`).

## Power

At the first move, about 23:33 on 2026-10-28, the cam joined Wi-Fi and was unreachable. The cause was a weak USB supply and cable. The AP saw the board's frames at -46 to -57 dBm with zero AP retries. The board sent its own gratuitous ARP but answered none of the host's broadcast ARP requests and only about 2 of 5 directed ones. Ping was 100% loss, "Host Unreachable". A better power brick and cable fixed it; the user reports it works.

Use a proper brick and cable. If the symptom comes back, check power before firmware. The same silence, IP from the reserved address and no ARP answer, is what `sudo ./tools/setup_iot_ap.sh` pins for a station that is associated ([docs/04](../04-firmware-liberation-and-network-isolation.md#host-access-point)). On 2026-10-30 the cam did that at `10.87.0.21` while associated at about -38 dBm ([Where it is](#where-it-is-2026-10-30)).

## The one-slot jam

Seen on the real cam at about 00:00 on 2026-10-29. After a burst of connects and drops, the cam's web server wedged. A test of 25 viewers dropping at random moments (50 ms to 2 s) left the cam answering ping and the API on `6053` but not `8080`: SYN unanswered, listen queue full. It recovered on its own after about 3 minutes; the first byte then took 3.3 s. Treat 3 minutes as one observation, not a figure.

What it looks like: ping fine, `6053` fine, `8080` silent. The page shows "Reconnecting" because `online` stays true. Do not hammer it. Every new connect or dropped request queues behind the one slot and makes the wait longer. Wait, and it drains.

Before this was fixed the panel fed the jam. Each open cams page connected to `8080` every 20 s for status. Every dial that timed out (5 s) left a request in the cam's queue that it later spent its one slot on. Every tab switch or Stop then Watch made a fresh connect and drop. The page gave up after 3 retries, so retries came in bursts. Restarting the panel appeared to fix the cam only because it stopped that traffic and let the cam drain. The panel process itself was not stuck: unit tests show it recovers when a cam hangs up mid-stream, goes quiet, or returns. The gentleness described under [One connection per cam](#one-connection-per-cam) and [The page](#the-page) is the fix.

Checked on the real cam through a throwaway panel on `127.0.0.1`, one viewer: the status call opened no connection to `8080`; the panel opened one connection when the viewer arrived, held it through the 10 s linger after the viewer left, then hung up (about 13 s after start for a 3 s viewer); the cam served a fresh viewer afterwards (first byte 0.05 s).

Not verified:

- The page in a real browser (only the node harness has run it).
- Recovery of the real cam across a real power loss with the new code.
- That the recovery time is always about 3 minutes.
- The user's own panel. It predates this code and needs one restart to get the shared proxy, the gentle status route, the linger, the cooling-off, the endless retry, and the reload.

## toby-cam-0

Renamed `printer-cam-0` on 2026-11-19 ([Printer cam](#printer-cam)). The rest of this section is its history under the old name.

The second MB0200, same board as `toby-cam-1`. Counting starts at 0 from here on. As of 2026-10-31 it had not been flashed, and esptool could not read a MAC. On 2026-11-02 `cam-flash` wrote the modem-sleep Rust image. On 2026-11-11 `tools/mesh.sh cam-flash /dev/ttyACM1` wrote the current release image and erased otadata. Port 6053 did not accept within 2 minutes. The panel row has `"place": "exterior"`, so Settings lists it under Exterior and the Toby page does not. The 2026-11-06 leaf flash was `toby-cam-2` ([ESP-NOW leaf](#esp-now-leaf)). The evening push did not reach this board ([Signed push](#signed-push)).

| Field | Value |
| --- | --- |
| Config | `archive/firmware/esphome/toby-cam-0.yaml`, static `10.87.0.23`. The Rust image takes the DHCP reservation for this MAC, `10.87.0.21` ([Rust image](#rust-image)) |
| Build | ESPHome compiled at RAM 45.0%, flash 15.4%. That YAML is not what was flashed |
| Attached | `/dev/ttyACM1`, USB path 11, at the 2026-11-11 flash (`303a:1001`, USB serial `44:bd:8d:7a:51:60`). The 2026-11-02 flash was `/dev/ttyACM0`, USB path 2. Path 2 is now the DAPLink, not this board |
| Running | The release image from the 2026-11-11 `cam-flash`. Otadata was erased. Port 6053 did not accept. The panel lists it as exterior |
| Wi-Fi MAC | `44:bd:8d:7a:51:60`, the reservation for `10.87.0.21` |

On 2026-10-31 esptool could not connect, and a 1200-baud touch did not help. It needs BOOT+RST for the first read. The 2026-11-02 `cam-flash` read the MAC and allowed it before the write ([Rust image](#rust-image)). The page row is in [Catalog sync](#catalog-sync). Port 6053 did not accept on that run, and no picture is showing. On the evening of 2026-11-02 it did not accept 3232, 6053, or 8080, and it was not pushed ([Signed push](#signed-push)).

```bash
ESPHOME_DEVICE=/dev/ttyACM0 archive/tools/esphome.sh mac            # hold BOOT, tap RST first
sudo ./tools/setup_iot_ap.sh allow <mac>
ESPHOME_DEVICE=/dev/ttyACM0 archive/tools/esphome.sh run toby-cam-0.yaml --device /dev/ttyACM0
```

## Printer cam

The cam for the 3D printer ([creality-ender3-v422.md](creality-ender3-v422.md)) is a cam row with `"role": "printer"` in `firmware/mesh/devices.jsonl` and the name series `printer-cam-N`. The role says where the cam is, not what it runs: it is the same Rust image as every cam, and `fleetd` still names a new S3 `toby-cam-N`. `tools/mesh.sh cam-role <mac> printer` renames a cataloged cam into that series and writes `boards.tsv` to match (`toby` puts it back). It opens no port and refuses a MAC the catalog has not read. `cam-flash` and `fleetd` find the row by MAC, so the name stays.

`tools/sync_panel_cams.py` gives a row with that role `"place": "printer"` once the cam answers on port 6053, and not before, so the panel row stays valid for a binary that does not know the place until the cam is up. A new row starts there. The address is still the cam's reservation in `10.87.0.21`–`49`, so the cam joins `tallow-iot`; the printer's Pi is on the house LAN and only powers it.

2026-11-19: the first printer cam is `printer-cam-0`, MAC `44:bd:8d:7a:51:60`, formerly `toby-cam-0` and the Exterior row (`10.87.0.21`, silent since its 2026-11-11 flash). It is plugged into the printer Pi's USB (`303a:1001`), which powers it.

2026-11-20 (00:00 to 00:10 MST), flashed in place with the 3 h Bell print running. The image never went to the Pi, because it holds the Wi-Fi password and the mesh key. A 60-line pyserial RFC 2217 server ran on the Pi on `127.0.0.1:2217` (pyserial 3.5 is there; nothing was installed), reached through `ssh -L 2217:127.0.0.1:2217`, and `esptool` v5.3.1 from the ESPHome container (`--network=host`) ran on rustlan: `chip-id` (read `44:bd:8d:7a:51:60`), then `write-flash --flash-mode dio --flash-freq 80m --flash-size 16MB 0x0 bootloader.bin 0x8000 pt.bin 0x10000 ota.bin` (hash verified), then `erase-region 0x9000 0x2000`. `pt.bin` is `espflash partition-table --to-binary partitions.csv`, and `ota.bin` is `tools/mesh.sh cam-image`. The server, tunnel, and its files were removed afterwards. The cam answered ping, port 6053 and a real MJPEG frame at `10.87.0.21` within a minute, and `/printer` on the redeployed panel streams it. The print kept going.

Things this showed:

- After boot the camera firmware takes the USB pins: the cam leaves the Pi's USB bus (no `/dev/ttyACM*`, no `303a` in `lsusb`). So there is no serial to read from the Pi once it runs, and a second flash needs BOOT+RST or the old image's boot window.
- The Pi's supply is marginal. `Undervoltage detected!` appeared at every cam boot and USB re-enumeration, and `get_throttled` is `0x50000`. Two earlier prints ended in `klippy_shutdown` (`Lost communication with MCU`) around the time the cam was plugged in, and the printer's CH340 dropped off the bus twice. Treat the cam on that Pi as a risk to prints until it has its own supply (a powered hub or a separate 5 V charger on a data-less cable).
- `sync_panel_cams.py` compared only id, name and address, so a place change was never written. It compares `rotation` and `place` now.

## Wi-Fi

`tallow-iot` only. In the ESPHome YAML the address is static (`manual_ip`, [docs/04](../04-firmware-liberation-and-network-isolation.md#esp32-nodes)), and a reservation is optional. The Rust image has no static address: it takes the reservation `cam-flash` writes ([Rust image](#rust-image)). There is no fallback AP, no captive portal, and no web server other than the cam stream. The node MAC goes on the accept list before it can associate.

## Where it is (2026-10-31)

`toby-cam-1` is taped to the wall, still unreachable at `10.87.0.21` on 2026-10-31 (ping fails, `node_check.py` gets no route to host), and not recovered.

As of 09:58 MDT that day it was running the build from the [2026-10-30 esphome-mesh trial](../01-bluetooth-server-hardware-and-proxies.md#esphome-mesh-removed). esphome-mesh is out of the repo, and the build is presumably still on this board. It has nothing to do with the [Rust mesh](../01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh), which runs on classic ESP32 boards only.

That build got past the 60 s safe-mode mark, so rollback did not apply. Then it hit a heap assert in `free` during Noise handshake teardown, `internal_min=444` bytes, and the cam stopped answering ARP.

`toby-cam-1.yaml` without esphome-mesh compiled (RAM 45.0%, flash 15.4%). It is not flashed.

Recovery, not yet done, is one of two paths:

- OTA with the neighbor pinned. `sudo ./tools/setup_iot_ap.sh` pins `10.87.0.21` only while this MAC is associated, and it needs the reservation line, which is still there. At 10:05 MDT on 2026-10-31 the host's entry was `INCOMPLETE`, so no pin was in place. Then `archive/tools/esphome.sh run toby-cam-1.yaml`.
- USB on the OTG port: `ESPHOME_DEVICE=/dev/ttyACM0 archive/tools/esphome.sh run toby-cam-1.yaml --device /dev/ttyACM0`. Download mode may be needed: hold BOOT, tap RST.

Not proven:

- Either recovery path on this board.
- `toby-cam-1` without esphome-mesh running on any board.

## Where it is (2026-10-30)

Superseded by [Where it is (2026-10-31)](#where-it-is-2026-10-31). Kept for the lease and ARP evidence.

`secrets/iot-ap/reservations` and `/etc/tallow/dnsmasq.hosts` reserve this board (`44:bd:8d:7a:51:60`) as `10.87.0.21`. At 2026-10-30 19:58:39 dnsmasq logged `cannot read /etc/tallow/dnsmasq.hosts: Permission denied` and offered `10.87.0.119`. `sudo ./tools/setup_iot_ap.sh` at 20:34 set `/etc/tallow` to mode `0711`. dnsmasq could read the hosts file and DHCPACK'd that MAC as `10.87.0.21`, and again at 21:48 after a group-key deauth. The station is associated at about -38 dBm. The board was not re-flashed. The 2026-10-29 image is still what is running.

The cam does not answer ARP for `10.87.0.21`. The AP's who-has goes unanswered. The cam sends IPv4 from `10.87.0.21` port `6053` to `10.87.0.1`. The host neighbor goes INCOMPLETE. Connects fail with "No route to host"; the panel logs `TimeoutError`, then `OSError`. The cams page returns 502. OTA to `10.87.0.21:3232` still failed.

`up` in the current `tools/setup_iot_ap.sh` pins a permanent neighbor for an associated reservation ([docs/04](../04-firmware-liberation-and-network-isolation.md#host-access-point)). That script has not been run. `10.87.0.21` is unpinned, and the panel still cannot open the stream.
