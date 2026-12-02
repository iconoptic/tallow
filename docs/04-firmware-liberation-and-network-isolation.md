# Firmware Liberation and Network Isolation

Cheap Wi-Fi lights phone home. Two complementary defenses:

1. **Contain** stock firmware on an IoT VLAN with no WAN (keep local APIs).
2. **Replace** firmware when the SoC is supported (permanent cloud cut).

## Strategy pick

| Device class | Preferred path |
| --- | --- |
| Beken `BK7231T` / `BK7231N` with known CloudCutter profile | OTA flash OpenBeken or LibreTiny ESPHome Kickstart |
| ESP8266 / ESP32 based bulbs/strips | Serial or OTA → ESPHome / WLED |
| BL602 / LN882H / W800 (OpenBeken targets) | OpenBeken when supported |
| Unknown silicon, proprietary BLE-only | Protocol RE + no cloud (BLE never needed WAN) |
| Tuya Wi-Fi you cannot flash yet | TinyTuya local keys + hard WAN block |

## Network isolation (non-invasive)

### Layout

```
[Trusted LAN]  ←→  [Controller server]
                        │
                        │ allow: server → IoT (TCP/UDP needed by drivers)
                        ▼
                   [IoT VLAN / SSID]
                        │
                        ✗ deny: IoT → WAN
                        ✗ deny: IoT → Trusted (optional; or allow mDNS reply only)
```

### Firewall principles (nftables / OpenWrt / whatever you use)

- IoT subnet: DHCP + DNS + **local NTP** only toward infrastructure.
- **Drop** IoT → RFC1918 except the controller (and maybe DNS/NTP).
- **Drop** IoT → WAN.
- **Allow** controller → IoT on ports used by your drivers (Tuya 6668, MagicHome 5577, Govee 4001–4003, HTTP 80 for OpenBeken/ESPHome, etc.).
- Optional: DNS sinkhole for `*.tuya*`, `*.govee*`, vendor MQTT hosts so devices fail fast instead of retry-storming.

### Why local NTP / DNS matter

Many stock firmwares soft-brick features or reboot-loop if they cannot reach cloud *and* cannot sync time. Serving NTP on-LAN and resolving vendor hosts to `0.0.0.0` or a blackhole IP reduces flapping.

### BLE note

Pure BLE lights never needed the internet. Isolation is about **Wi-Fi** stock firmware and any dual-radio bridge that still opens sockets. The H7020 stays off this SSID ([devices/govee-h7020.md](devices/govee-h7020.md)). The Cync bulb is not pure BLE: it is a Direct Connect bulb with Wi-Fi, found on the house LAN on 2026-12-01 (`192.168.86.53`). It has no association on this SSID yet. Moving it here is the sandbox plan in [devices/cync-bulb.md](devices/cync-bulb.md#sandbox). The Brother PT-D600 is USB on this host and has no radio, so it never joins this SSID ([devices/brother-pt-d600.md](devices/brother-pt-d600.md)).

The host Bluetooth seed is `tools/setup_iot_ble.sh` on the access-point stick's controller. `up` refuses unless hostapd is up on that stick's netdev, and inbound pairing stays closed. The radio, the allow file, and the commands are in [docs/01](01-bluetooth-server-hardware-and-proxies.md#this-host).

## Host access point

`tools/setup_iot_ap.sh` brings up this machine's IoT SSID. Run it with sudo; re-running it does not rotate the passphrase.

One 2.4 GHz SSID on the Realtek combo (USB `0bda:d723`, driver `rtw88_8723du`). The script binds that stick by USB id. The Kootech stick (USB `0bda:b812`) is not the access point. The default name is `tallow-iot`. WPA2-PSK, HT20, station isolation. The access point is `10.87.0.1/24`. DHCP offers no default route. DNS on this host answers every name with `0.0.0.0`. Chrony serves time to `10.87.0.0/24`. Firewall zone `tallow-iot` accepts DHCP, DNS, and NTP from that subnet and drops the rest. There is no masquerade and no port forward, so the LAN, Docker, Podman, and libvirt have no path in. `tools/setup_iot_ap.sh` refuses `docker*`, `podman*`, `virbr*`, and `br-*` interfaces.

The accept list starts empty. The SSID is up, and nothing can associate until its MAC is allowed. SSID, passphrase, saved channel, channel lock (`channel.lock`), survey advice, the accept list, and node reservations live in `secrets/iot-ap/` (gitignored, directory `0700`, files `0600`).

```bash
sudo ./tools/setup_iot_ap.sh
sudo ./tools/setup_iot_ap.sh status
sudo ./tools/setup_iot_ap.sh allow aa:bb:cc:dd:ee:ff
sudo ./tools/setup_iot_ap.sh revoke aa:bb:cc:dd:ee:ff
sudo ./tools/setup_iot_ap.sh reserve aa:bb:cc:dd:ee:ff 10.87.0.22
sudo ./tools/setup_iot_ap.sh unreserve aa:bb:cc:dd:ee:ff
sudo ./tools/setup_iot_ap.sh apply-channel
sudo ./tools/setup_iot_ap.sh pin-channel 1
sudo ./tools/setup_iot_ap.sh pin-channel off
```

A vendor cloud can be replaced by a local stand-in without opening the zone. `redirect DOMAIN 10.87.0.1` makes dnsmasq answer that name and its subdomains with this host (everything else still answers `0.0.0.0`; the only target it accepts is the AP's own address; it restarts dnsmasq). `host-port IP PORT` adds one zone rich rule that lets one node address (`10.87.0.20`–`49`) open one TCP port above 1023 on this host, and nothing else; `up` re-syncs the rules, so they survive it. Both lists live in `secrets/iot-ap/` (`redirects`, `host_ports`) like the rest, and `unredirect` and `host-port-close` take a line out. `tools/cync_sandbox.sh` uses all four for the Cync bulb ([device note](devices/cync-bulb.md#sandbox)). The validators were tested on their own; the privileged paths ran once on 2026-12-01, and the two stations then on the AP stayed associated.

Reservations are optional. An ESPHome node sets its own static address ([ESP32 nodes](#esp32-nodes)). `reserve` records `mac,ip` in `secrets/iot-ap/reservations` and publishes `/etc/tallow/dnsmasq.hosts` (`dhcp-hostsfile`). A node address is `10.87.0.20`–`10.87.0.49`. The dynamic pool stays `10.87.0.50`–`10.87.0.200`. `status` lists the reservations, the saved channel, and the channel lock (`off` when `channel.lock` is absent). `unreserve` drops a line, publishes the file, and signals dnsmasq to re-read it.

dnsmasq reads `dnsmasq.conf` as root, drops to user `dnsmasq`, and only then opens the hosts file. The script sets `/etc/tallow` to mode `0711` (traversable, not listable) and checks that user `dnsmasq` can read `dnsmasq.hosts`. `hostapd.conf` stays `0600`. Mode `0700` hides the file: dnsmasq logs `cannot read /etc/tallow/dnsmasq.hosts: Permission denied` and offers a pool address.

When a lease disagrees with a reservation, `up` stops dnsmasq, drops those leases, starts dnsmasq, deauthenticates those stations, and waits up to 15 seconds for the reserved address to answer. A changed `reserve` does the same while dnsmasq is running.

`up`, `reserve`, and `unreserve` pin a permanent neighbor for each reservation whose MAC is associated on the AP (`ip neigh replace <ip> lladdr <mac> dev <iface> nud permanent`). The pin is removed when that MAC is not associated, or when the address is no longer reserved. A node with no reservation gets no pin.

There is no second survey radio. Scanning this interface would take it out of access-point mode, so the survey timer is retired. `up` disables and deletes `tallow-iot-combo-bt-off.service`, `tallow-iot-survey.service`, `tallow-iot-survey.timer`, and `/etc/udev/rules.d/80-tallow-combo-bt.rules`. `survey-timer` does not scan. It records that this radio is the access point. `combo-bt-off` does not rfkill or power off Bluetooth. It logs that the controller is the seed and stays on.

When a channel is already saved, `up` does not scan. When none is saved and hostapd is down, `up` surveys this radio once before hostapd starts. When none is saved and hostapd is already up, `up` saves channel 6 and does not scan. `pin-channel 1`, `6`, or `11` writes that saved channel and `secrets/iot-ap/channel.lock`, and restarts hostapd when the access-point unit is already installed. `pin-channel off` clears the lock and leaves the saved channel. `apply-channel` copies a recommendation already in `secrets/iot-ap/advice` and does not scan. It exits with an error while the lock disagrees with that recommendation. The mesh is compiled for channel 1, and a camera speaks ESP-NOW only when this access point's primary channel is already 1 ([Mesh nodes](#mesh-nodes)). That command has not been run:

```bash
sudo ./tools/setup_iot_ap.sh pin-channel 1
```

`sudo ./tools/setup_iot_ap.sh` and `sudo ./tools/setup_iot_ble.sh` have not been run for this binding. The live host still has the old units. No board was flashed. Cameras still join by the SSID and passphrase in the image ([Mesh nodes](#mesh-nodes)).

### ESP32 nodes

ESPHome nodes (retired; configs in `archive/firmware/esphome/`) joined this SSID as stations and talked only to this host ([docs/01](01-bluetooth-server-hardware-and-proxies.md#tallow-nodes)). They are not a second AP on this machine. Classic mesh nodes do not join it at all ([Mesh nodes](#mesh-nodes)). Each Rust cam takes a DHCP reservation in `10.87.0.21`–`49` (`toby-cam-0` keeps `10.87.0.21`) and reads its Wi-Fi from gitignored `firmware/cam/secrets.yaml`. On 2026-11-02 `cam-flash` wrote a modem-sleep image. The 2026-11-06 leaf flash is in the [device note](devices/keyestudio-mb0200-s3-cam.md#esp-now-leaf). The evening `cam-push` is in the [device note](devices/keyestudio-mb0200-s3-cam.md#signed-push).

| Address | Node | Config |
| --- | --- | --- |
| `10.87.0.20` | Bare `node-mb0200` | `archive/firmware/esphome/node-mb0200.yaml` |
| `10.87.0.21` | Reservation for `44:bd:8d:7a:51:60` (`toby-cam-0`). ESPHome `toby-cam-1` was unreachable here. The Rust image takes it by DHCP. The modem-sleep build was flashed on 2026-11-02. On 2026-11-11 USB `cam-flash` of `/dev/ttyACM1` wrote the current release image. Port 6053 did not accept. The panel row is exterior ([device note](devices/keyestudio-mb0200-s3-cam.md#toby-cam-0)). The 2026-11-06 leaf flash was `toby-cam-2` ([device note](devices/keyestudio-mb0200-s3-cam.md#esp-now-leaf)). The evening push did not reach this address ([device note](devices/keyestudio-mb0200-s3-cam.md#signed-push)) | `archive/firmware/esphome/toby-cam-1.yaml`. Rust image: `firmware/cam` ([device note](devices/keyestudio-mb0200-s3-cam.md#rust-image)) |
| `10.87.0.22` | Optional reservation for mesh `node-0` (`70:4b:ca:04:21:64`). The YAML is still named `node-1`. That board is not on this SSID | `archive/firmware/esphome/node-1.yaml` |
| `10.87.0.23` | `toby-cam-1` (`44:bd:8d:7a:50:cc`) took this by DHCP on 2026-11-02 and was added to the panel. ESPHome `toby-cam-0` was compiled for this address and not flashed | `archive/firmware/esphome/toby-cam-0.yaml`. Rust image: `firmware/cam` ([device note](devices/keyestudio-mb0200-s3-cam.md#catalog-sync)) |
| `10.87.0.24` | `toby-cam-2` (`b8:1f:3f:ab:c5:60`). On 2026-11-06 USB `cam-flash` wrote the 16384-stack leaf here and erased otadata. Port 6053 does not accept. The 24576 image is not on this board | `firmware/cam` ([device note](devices/keyestudio-mb0200-s3-cam.md#esp-now-leaf)) |
| `10.87.0.25` | `toby-cam-3` (`44:bd:8d:7c:20:c4`). The evening push stored an image here. `cam-yield` marked this MAC external. It is not a station on `tallow-iot` | `firmware/cam` ([device note](devices/keyestudio-mb0200-s3-cam.md)) |

Each ESPHome node's YAML set a static address (`manual_ip`) in `10.87.0.20`–`10.87.0.49`, outside the DHCP pool. `use_address` is where the host dials. A node's mDNS stays at ESPHome's default; the host does not use it. A station MAC goes on the accept list with `allow` before it can associate. Nodes do not depend on `reserve`. It is optional. A reservation still gives a board that asks for DHCP a fixed lease, and the neighbor pin reads it.

This host opens every connection to a node: `6053` (ESPHome API), `3232` (OTA), and `8080` (a cam's stream). The zone opens nothing from its side. `ap_isolate=1` stops node-to-node Wi-Fi through the AP. On 2026-10-28 the first node joined: one MB0200, as `relay-mb0200` at `10.87.0.20` and then `toby-cam-1` at `10.87.0.21`. The host reached it on all three ports ([device note](devices/keyestudio-mb0200-s3-cam.md#on-the-board-2026-10-28)).

The Rust cam image is a DHCP client, so for cams a reservation is required, not optional: `tools/mesh.sh cam-flash` reserves that MAC's address before it writes. A reservation already on file skips `sudo`. A failed reserve stops the flash. `cam-push` sends only to such an address. After the write `cam-flash` waits up to 2 minutes for port 6053 to accept and for the panel sync to succeed ([device note](devices/keyestudio-mb0200-s3-cam.md#catalog-sync)). `secrets/iot-ap/reservations` and `/etc/tallow/dnsmasq.hosts` include `10.87.0.21` for the MB0200 (`44:bd:8d:7a:51:60`) and `10.87.0.22` for the classic ESP32 (`70:4b:ca:04:21:64`, mesh `node-0`; the file is still `node-1.yaml`). Later cam addresses are in the table above. Both lines predate static addresses. The `10.87.0.22` line is optional; the `10.87.0.21` line is now `toby-cam-0`'s cam reservation. `sudo ./tools/setup_iot_ap.sh` at 2026-10-30 20:34 set `/etc/tallow` to mode `0711`. dnsmasq could read the hosts file and DHCPACK'd the MB0200 as `10.87.0.21`. Both MACs are on the accept list. On 2026-10-31 neither board is on this SSID: the MB0200 is unreachable ([device note](devices/keyestudio-mb0200-s3-cam.md#where-it-is-2026-10-31)), and the classic ESP32 runs the mesh ([its note](devices/esp32-devkit.md#where-it-is-2026-10-31)). On 2026-11-02 `cam-flash` read `44:bd:8d:7a:51:60` for `toby-cam-0`, the reservation above. The station associated and was then dropped ([device note](devices/keyestudio-mb0200-s3-cam.md#rust-image)).

### Mesh nodes

Classic mesh nodes join no Wi-Fi. They take no address and no accept-list line, and nothing they do touches `tallow-iot`. They speak ESP-NOW to each other on channel 1, and the root reaches this host over USB serial ([docs/01](01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)). There is no IP on the mesh, so it adds no route in or out. `firmware/mesh/node` still associates to nothing and opens no socket.

A camera in `firmware/cam` may hold `firmware/mesh/mesh.key` and speak ESP-NOW to those nodes as a leaf. It still associates to `tallow-iot` for its stream (port `8080`), the panel check (`6053`), and its signed update (`3232`). A mesh OTA image uses that same inactive slot. It does not route between them: a mesh frame is never written to a socket, and a TCP byte is never written to ESP-NOW. `ap_isolate` is unchanged. The camera does not call `esp_wifi_set_channel`. Its ESP-NOW stays down unless this AP's primary channel is 1, and MJPEG still runs. Until `pin-channel 1` above is run, a camera's picture can be up and its mesh radio down ([device note](devices/keyestudio-mb0200-s3-cam.md#esp-now-leaf), [docs/01](01-bluetooth-server-hardware-and-proxies.md#camera-leaves)).

The desk unit (`firmware/desk`) is not a mesh member and does not associate yet ([device note](devices/epaper-bt-node.md#status-path)).

Every member shares one key, and that key is the whole membership list. It lives in gitignored `firmware/mesh/mesh.key` because `secrets/` is root-owned. `tools/mesh.sh key` writes it once. Every classic node is built with it, and a camera build bakes the same file. A build with no key stops, so joining is never open. `fmt` does not read it. A frame sealed with another key is rejected. There is no per-node revocation.

The key sits in more places than `mesh.key`, so each one is kept private:

- The node build and the cam build each write `mesh_key.bin` into the cargo output directory at mode `0600`, as private as the key file it came from. The cam build reads `/run/mesh-key`. `fmt` does not bake it.
- The built ELF and image embed the key, and cargo makes them world-readable. After a build, `tools/mesh.sh build` and `tools/mesh.sh check` remove group and other access from `firmware/mesh/node/target`. `hide_cam_target` leaves `firmware/cam/target` at mode `0700`, because the cam image holds the Wi-Fi password and the mesh key. `check --fast` builds no node or cam image, so it does not touch either of those trees.
- The desk build writes the Wi-Fi password and the bearer token into the cargo output directory at mode `0600`. The scaffold does not link those bytes into the program. `hide_desk_target` still leaves `firmware/desk/target` at mode `0700`, because those files sit in that tree. It does not hold the mesh key. `check` without `--fast` builds it from a throwaway secrets file and does not read the user's file. `check --fast` runs `desk-check` and builds no desk image ([device note](devices/epaper-bt-node.md#build)).
- A mesh board's flash holds the key, so a backup does too. `tools/mesh.sh backup` writes `data/firmware-backups/` at mode `0700` and each file at `0600`. The three backups taken on 2026-10-31 were chmodded to match ([board note](devices/esp32-devkit.md#back-up)). `cam-backup` uses that writer. `cam-backup` has not been run. On 2026-11-06 `cam-flash` wrote the leaf image to `toby-cam-2`, and that image holds the mesh key ([device note](devices/keyestudio-mb0200-s3-cam.md#esp-now-leaf)). A backup of that board would hold the key. The 24576 image is built and not flashed.

Do not copy any of these out of the tree, and do not paste their contents anywhere.

The OTA signing seed is a second file, gitignored `firmware/mesh/ota.key`, mode `0600`. `tools/mesh.sh ota-key` also writes the public half to tracked `firmware/mesh/ota.pub`, once, and refuses to overwrite either file. Both are on disk. `firmware/mesh/node/build.rs` bakes in the mesh key and the public half. The container mounts `firmware/mesh/ota.pub` read-only at `/run/ota.pub`. The build does not read the seed. Do not copy the seed or paste it.

`tools/mesh.sh ota-image` writes `firmware/mesh/node/target/ota.bin` at mode `0600`. That directory is private, the same treatment as the ELF, because the image contains the mesh key. `tools/mesh.sh ota-sign <image> <node|cam> <version>` (`cam0` is the same product) signs the image's SHA-256 with the product and version, using `openssl pkeyutl -sign -rawin`, and writes the 69-byte `<image>.sig`. Podman 5.8.7 rejects `uid=` and `gid=` on its tmpfs. The evening cam signing is in the [cam note](devices/keyestudio-mb0200-s3-cam.md#signed-push). It has not signed a node image onto a mesh board. The panel page `/ota` sends `firmware/mesh/node/target/ota.bin` and `ota.bin.sig` ([docs/01](01-bluetooth-server-hardware-and-proxies.md#firmware-update)). The node behaviour is in [docs/01](01-bluetooth-server-hardware-and-proxies.md#source-ahead-of-the-boards-frame-version-0xa9).

A node is never connectable, and it accepts no connection from any device. It answers Classic inquiry only for 60 s after `D` on its own serial port. Since the 2026-10-31 flash, its inquiry ends 200 ms early, so it pages no device that has no name in its EIR ([docs/01](01-bluetooth-server-hardware-and-proxies.md#flashed-2026-10-31-the-cross-check-build)). The GATT client, built and not flashed, opens connections only to addresses on its whitelist.

## Satellite hosts

A satellite host runs open software the user builds. The only one is the printer Pi, `tallow-printer`. It opens no vendor cloud connection, and it sits on the house LAN. Its own firewall admits only `rustlan` and named workstations. It never joins `tallow-iot`, and `tallow-iot` never gets a route to it. The plan is [Ender 3 on Klipper](plans/2026-11-18-ender3-klipper/README.md).

MainsailOS's default `trusted_clients` includes `10.0.0.0/8`; the printer uses exact addresses ([b-pi-host.md](plans/2026-11-18-ender3-klipper/b-pi-host.md)).

## tuya-cloudcutter (OTA cloud cut + flash)

Clone: `references/firmware-liberation/tuya-cloudcutter`

### What it does

Exploits vulnerable Tuya BK7231T/N firmware profiles over Wi-Fi to:

1. Detach the device from Tuya cloud, and/or
2. OTA-install third-party firmware (OpenBeken UG bins or LibreTiny ESPHome Kickstart).

No soldering when a matching **device profile** exists. Patched / newer Tuya versions may require UART.

### High-level procedure

1. Linux host with Wi-Fi + Docker + NetworkManager (per upstream `INSTRUCTIONS.md`; the rest of this repo uses rootless Podman, and CloudCutter has not been run under it).
2. Identify module (`WB2L` ≈ BK7231T, `CB2L` ≈ BK7231N) and Tuya firmware version from the Smart Life app.
3. Put bulb in slow-blink AP mode (usually power-cycle 3–6 times).
4. Run `./tuya-cloudcutter.sh`, select profile + custom firmware from `custom-firmware/`.
5. Reboot to AP again when instructed; OTA completes ~30s.
6. Join the new AP (`OpenBK…` or `kickstart-…`), open `192.168.4.1`, join your IoT SSID, finish pin/GPIO config.

Upstream docs: LibreTiny [CloudCutter guide](https://docs.libretiny.eu/docs/flashing/tools/cloudcutter/).

### Custom firmware choices

| Firmware | Best for |
| --- | --- |
| **OpenBeken** (`OpenBK7231T_App`) | TuyaMCU mapping, MQTT, HA discovery, Beken/BL602/LN882H/W800 family |
| **LibreTiny ESPHome Kickstart** | Stay in ESPHome YAML world after pin scan |

Bins ship under cloudcutter’s `custom-firmware/`; replace with newer releases from OpenBeken / esphome-kickstart when needed (keep `bk7231t` / `bk7231n` in filenames).

## Inspect a dumped BK7231 image before flashing

If you have a UART/SPI flash dump (or an extracted OTA blob), inspect it with REA before deciding “RE the protocol” vs “flash OpenBeken”:

```bash
# Host deps: ./tools/install_re_toolchain_fedora.sh (binwalk + unblob)
npx -y rea-agents@6.7.0 inspect-firmware-regions captures/bk7231_dump.bin
npx -y rea-agents@6.7.0 extract-firmware captures/bk7231_dump.bin captures/fw-out/
```

Look for partition layout, embedded configs, and whether the dump matches a known CloudCutter / OpenBeken target. Hand interesting ELF regions to REA’s Ghidra lane if needed. Keep dumps under `captures/` (gitignored).

## OpenBeken

Clone: `references/firmware-liberation/OpenBK7231T_App`

After flash:

- Configure Wi-Fi via captive portal.
- Import extracted Tuya GPIO / flag config when available.
- For lamps with a **separate TuyaMCU**, flash only the Wi-Fi module; sniff UART dpIDs and map them in OpenBeken (power, colour, effects).
- Prefer MQTT / HTTP local control; keep the device on the IoT VLAN anyway.

## ESPHome / WLED / LibreTiny

- ESP-based addressable strips → **WLED** or ESPHome `light` / `neopixelbus`.
- Beken via LibreTiny → ESPHome configs after Kickstart pin discovery.
- Use Ethernet ESP32 proxies for BLE leftovers ([doc 01](01-bluetooth-server-hardware-and-proxies.md)).

## Safety and expectations

- CloudCutter can soft-brick unsupported profiles — match firmware version carefully; have UART clips ready for favorites.
- Opening sealed bulbs voids warranty and can expose mains — unplug and discharge before probing.
- Liberated devices still need good Wi-Fi and unique hostnames; document MAC → room → driver in inventory (future phase).
- Stock “local only” modes are not trust boundaries; **WAN block** remains wise even with local keys.

## Related

- [02 Reverse engineering playbook](02-reverse-engineering-playbook.md)
- [03 Known light protocols matrix](03-known-light-protocols-matrix.md)
- [05 Target webapp architecture](05-target-webapp-architecture.md)
