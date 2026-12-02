# tallow

Cheap light, kept local.

The strings and bulbs already in the house, driven over BLE and Wi-Fi from one place on the LAN. Vendor apps stay outside.

A full device inventory and the universal controller are later. The LAN panel is the slice that runs now: a menu, the H7020 page ([docs/devices/govee-h7020.md](docs/devices/govee-h7020.md)), the Cync page ([docs/devices/cync-bulb.md](docs/devices/cync-bulb.md)), the labels page ([docs/devices/brother-pt-d600.md](docs/devices/brother-pt-d600.md)), and cameras plus settings ([docs/devices/keyestudio-mb0200-s3-cam.md](docs/devices/keyestudio-mb0200-s3-cam.md)). The live panel binary was not restarted for the Cync page or the labels page. A Rust mesh of ESP32 nodes hears Bluetooth around the house and reports it to this host; control over it is not built ([docs/01](docs/01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)). Moving the firmware and the host runtime to Rust is planned in [docs/plans/2026-10-31-rust-conversion.md](docs/plans/2026-10-31-rust-conversion.md). This repo is the bench: reference clones, reverse-engineering playbooks, hardware guidance, and discovery scripts.

## Quick start

```bash
# Pull curated upstream references (gitignored; re-run on fresh clones).
# A fresh clone checks out the revision pinned in tools/references.lock.
./tools/clone_references.sh
./tools/clone_references.sh --latest   # newest revisions instead, for repos not yet cloned
./tools/clone_references.sh --check    # report clones that are missing or differ from the lock

# Tooling venv (PEP 668: do not pip install system-wide)
python -m venv .venv
.venv/bin/pip install -r tools/requirements.txt

# REA host toolchain (JDK 21, Ghidra, JADX JAR, unblob, Frida, …) — Fedora
./tools/install_re_toolchain_fedora.sh
# Then restart Cursor so .cursor/mcp.json (REA MCP) loads.

# BLE discovery (needs BlueZ + adapter permissions)
.venv/bin/python tools/ble_discover.py --scan-seconds 15 --lights-only
.venv/bin/python tools/ble_discover.py --connect-gatt --address AA:BB:CC:DD:EE:FF -o discovery.json

# Parse an Android HCI snoop for ATT writes
.venv/bin/python tools/parse_btsnoop.py path/to/btsnoop_hci.log --hex

# LAN panel and broker, as the broker user from a login session, not root.
# The login must be in dialout. The panel unit starts through sg dialout,
# because a user service does not receive the login's groups.
# The checkout must be ~/Projects/tallow.
# Header of tools/deploy_panel.sh is the command source of truth.
# Menu at /, H7020 at /lights, cams at /cams, exterior at /exterior,
# the printer cam at /printer, slice at /slice, devices at /devices,
# traffic at /traffic, agent at /agent, radio at /sdr, soundbar at /soundbar,
# cync at /cync, labels at /labels, settings at /settings.
# Radio page: docs/devices/hermes-1-rtl-sdr.md
# Flexus page: docs/devices/klipsch-flexus-core-100.md
# Cync page: docs/devices/cync-bulb.md
# Labels page: docs/devices/brother-pt-d600.md
# tools/klipsch_ble.py serve   # held link for /soundbar; exits after 90s idle or when the bar drops the link
# sudo ./tools/setup_pt_d600.sh   # udev rule and lp group for /labels; written, not run
# Rebuild its receiver bundle (header of tools/radio/build.mjs):
#   node tools/radio/build.mjs
#   node tools/radio/build.mjs --keep
# Traffic log: docs/01#traffic-log
# Firmware update, linked from /traffic: docs/01#firmware-update
# The agent page is only the terminal: docs/devices/govee-h7020.md#agent-page
# Bind, password, scenes, the units, and the agent socket: docs/devices/govee-h7020.md
# The panel also runs tallowd on the host's Bluetooth adapter, and on the root
# board when one is plugged in, and keeps data/mesh/map.json
# (--mesh off, --mesh-port <path>; docs/01).
tools/deploy_panel.sh


# Rust builds, in a pinned container (rootless Podman). Header of tools/mesh.sh has the usage.
# Design and results: docs/01. Boards: docs/devices/esp32-devkit.md
tools/mesh.sh check                # every offline gate, with firmware clippy and the node, cam, and desk builds
tools/mesh.sh check --fast         # the same, skipping firmware clippy and those builds; still runs desk-check
tools/mesh.sh mutants              # mutation tests for the mesh core, the host senders and broker, and the cam's push logic; slow, so check does not run them
tools/mesh.sh fmt                  # format all Rust in place
tools/mesh.sh test                 # mesh core tests, on this machine
tools/mesh.sh daemon check         # fmt, clippy, and tests for host/
tools/mesh.sh daemon fmt           # cargo fmt for host/ (check fails on unformatted code)
tools/mesh.sh daemon build         # release build of tallowd
tools/mesh.sh daemon run /dev/ttyUSB0 --out data/mesh/map.json   # tallowd on the root's port; writes the map while it runs; a running panel pauses its own copy while this holds the port
tools/mesh.sh daemon gatt /dev/ttyUSB0 --target <id> <subcommand>   # tallowd gatt on the root's port; same container as daemon run; not run on a board
tools/mesh.sh key                  # write the gitignored firmware/mesh/mesh.key once
tools/mesh.sh ota-key              # write the gitignored ota.key (private) and tracked ota.pub, once each
tools/mesh.sh ota-image            # write the node app image to firmware/mesh/node/target/ota.bin
tools/mesh.sh ota-sign <image> <node|cam> <version>
                                   # cam0 is the same product; sign <image> for that product and version with ota.key; write the 69-byte <image>.sig
tools/mesh.sh daemon ota /dev/ttyUSB0 --image <file> --sig <file> [--target <id>]
                                   # one node at a time unless --target names one id;
                                   # only a lower version of the signed product;
                                   # opens the root port only then (that open resets the root);
                                   # the container mounts the map and only that image and signature;
                                   # not run on a board. The panel page /ota always passes --target
                                   # for that one id (docs/01#firmware-update)
tools/mesh.sh build                # release image for a classic ESP32
tools/mesh.sh size                 # image size against the OTA slot
tools/mesh.sh cam-build            # release image for an ESP32-S3 cam; needs firmware/mesh/mesh.key
tools/mesh.sh idf-s3 <src-dir> -- <cargo args>
                                   # an ESP32-S3 crate that is not the station image;
                                   # mounts firmware/cam-hal read-only; no Wi-Fi file, mesh key, or OTA key
tools/mesh.sh idf-flash <port> <elf> <bootloader> <partitions>
                                   # write those files; no reservation, no panel, no wait on port 6053
tools/mesh.sh cam-yield <mac>      # mark that MAC external. cam-flash refuses it, and learn leaves the row
                                   # (docs/devices/keyestudio-mb0200-s3-cam.md)
tools/mesh.sh cam-role <mac> printer|toby
                                   # printer renames a cataloged cam into printer-cam-N and the panel puts it on /printer.
                                   # toby is the default. Opens nothing
                                   # (docs/devices/keyestudio-mb0200-s3-cam.md#printer-cam)
tools/mesh.sh cam-size             # cam image size against its OTA slot
tools/mesh.sh desk-check           # fmt, clippy, and tests for firmware/desk-core; does not read secrets.yaml
tools/mesh.sh desk-build           # release image for the XIAO ESP32-S3 desk unit; needs firmware/desk/secrets.yaml
tools/mesh.sh desk-size            # desk image size against its 0x300000 slot
tools/mesh.sh desk-flash <port> <elf> <bootloader> <partitions>
                                   # 8 MB flash; erases otadata; no reservation and no panel
                                   # ran once on 2026-11-30 (docs/devices/epaper-bt-node.md#build)
# Desk host path. Written, not run on hardware or a live bus. Nothing was paired.
# C5 is blocked on the U5 paste. Script headers are the usage.
./tools/setup_desk_audio.sh status
./tools/setup_desk_audio.sh pair <receiver-mac>
./tools/setup_desk_audio.sh forget <receiver-mac>
.venv/bin/python tools/desk_status.py init --device 10.87.0.49 --mac <receiver-mac>
.venv/bin/python tools/desk_status.py once
.venv/bin/python tools/desk_status.py run
./tools/install_desk_bridge.sh
                                   # (docs/devices/epaper-bt-node.md#audio-path)
                                   # (docs/devices/epaper-bt-node.md#status-path)
tools/mesh.sh cam-image            # write the cam app image to firmware/cam/target/ota.bin
tools/mesh.sh cam-flash <port>     # any ESP32-S3: read the chip, name it by MAC (next toby-cam-N),
                                   # reserve its own address in 10.87.0.21-49 (the image uses DHCP;
                                   # a reservation already on file skips sudo; a failed reserve
                                   # stops before the write),
                                   # allow the station address and its Bluetooth address on tallow-iot,
                                   # and write the image, this build's bootloader, and erase
                                   # otadata, then wait up to 2 minutes for port 6053 to accept
                                   # and the panel sync to succeed (an address already in
                                   # data/panel/cams.json is not enough). Leaf flash:
                                   # docs/devices/keyestudio-mb0200-s3-cam.md#esp-now-leaf
tools/mesh.sh cam-backup <port>    # refuses a CP2102 port; save that cam's whole flash; not run
tools/mesh.sh cam-frame            # print one host-built multipart sample on stdout
tools/mesh.sh cams                 # contact each catalog cam on port 6053 and
                                   # add the ones that answer to data/panel/cams.json.
                                   # A row already on that address takes the catalog id.
                                   # Opens no serial port. Ran on 2026-11-02 (device note)
tools/mesh.sh cam-push <address> <image>
                                   # send <image> and <image>.sig to <address>:3232 (a catalog cam's reservation) and wait for the cam's result.
                                   # Exits non-zero on anything but ok. Refuses every other address.
                                   # Does not read ota.key. Evening of 2026-11-02
                                   # (docs/devices/keyestudio-mb0200-s3-cam.md#signed-push)
tools/mesh.sh ports [--read]       # list attached boards; a CP2102 board is (unverified), named by its socket;
                                   # --read reads each chip (resets it) and records it by MAC
tools/mesh.sh fleet [--no-probe]   # each catalog board: current with this build, heard in the mesh map, cam address and port 6053; opens no serial port
tools/mesh.sh identify /dev/ttyUSB0   # esptool flash-id, and record the chip by MAC; opens the port, so a CP2102 resets; any tty, not only a listed board
# flash, monitor, backup, bench, daemon run, daemon gatt, and daemon ota open only a CP2102
# /dev/ttyUSB* port in any socket, or another bridge whose path last read as esp32.
# Those seven, and identify, write data/mesh/pause while they hold the port, so a running panel lets go of the root and takes it back. They wait up to 10 s. cam-flash and cam-backup do not.
tools/mesh.sh flash /dev/ttyUSB0   # read the chip and MAC, refuse anything but a classic ESP32,
                                   # learn a new one as the next node-N, allow its Bluetooth
                                   # address on tallow-iot, then write the image and this build's
                                   # bootloader. The USB socket is not the board: the MAC is.
                                   # Prints the map id, MAC bytes 2 through 5 little-endian.
tools/fleetd.sh                    # hand-started USB flasher; identify, then rewrite devices.jsonl and boards.tsv; a USB serial MAC that is not the catalog row is refused; each poll contacts catalog cams on port 6053; Ctrl-C stops it; not a login service; ran on 2026-11-02 (docs/01)
tools/mesh.sh monitor /dev/ttyUSB0 30   # print a board's serial output for 30 s
tools/mesh.sh backup /dev/ttyUSB0  # save a board's whole flash to data/firmware-backups/ (mode 0600; it holds the mesh key)
tools/mesh.sh bench /dev/ttyUSB0 --deny <id-hex> --seconds 900   # hold the port, refuse a root id, print @ lines
# Panel HTTP contract: starts its own previews against host/target/release/tallowd (tools/mesh.sh daemon build), reads nothing under secrets/, and always checks /devices, /api/mesh/map, /traffic, /ota, and /agent
.venv/bin/python tools/tests/panel_contract.py
# Another tallowd build
.venv/bin/python tools/tests/panel_contract.py --panel-command 'path/to/tallowd panel --preview'
# Printer config for the Ender 3 on tallow-printer. Header of tools/printer.sh is the source of truth.
tools/printer.sh validate [--stock] [cfg]   # batch-check a config; --stock exits 0 (device note Config)
tools/printer.sh push [--dry-run]           # copy config to the Pi; the user's command; not run (D3)
tools/printer.sh pull [--dry-run] [--force] # copy SAVE_CONFIG back; dry-run listed mainsail.cfg (D3)
tools/printer.sh status                     # read-only check of the Pi; exits 0 (device note Host)
tools/printer.sh fw-fetch                   # copy the MCU build off the Pi (device note Firmware build)
# Push filament through the Ender 3 nozzle until Ctrl-C. Header of tools/clear_nozzle.sh is the source of truth.
tools/clear_nozzle.sh
tools/clear_nozzle.sh --temp 210 --speed 2 --chunk 20 --max 2000   # --max 0 means no length cap (device note Clear a clog)
# Slice an STL on this host. Header of tools/slice_stl.py; guide: printer/ender3/slicer.md
tools/slice_stl.py part.stl                 # slice and check
tools/slice_stl.py part.stl --send          # and put it on the printer's file list
```


## Repository map

| Path | Purpose |
| --- | --- |
| [docs/01-bluetooth-server-hardware-and-proxies.md](docs/01-bluetooth-server-hardware-and-proxies.md) | Host Bluetooth seed, USB adapters, ESP32 BLE proxies, and the Rust mesh: design and measured results |
| [docs/02-reverse-engineering-playbook.md](docs/02-reverse-engineering-playbook.md) | REA (JADX/Ghidra/ADB/Frida/tshark), btsnoop, btmon workflow |
| [docs/03-known-light-protocols-matrix.md](docs/03-known-light-protocols-matrix.md) | Fingerprints for ELK-BLEDOM, Tuya, MagicHome, Govee, … |
| [docs/04-firmware-liberation-and-network-isolation.md](docs/04-firmware-liberation-and-network-isolation.md) | Host IoT access point, isolation boundary, CloudCutter / OpenBeken |
| [docs/05-target-webapp-architecture.md](docs/05-target-webapp-architecture.md) | FastAPI blueprint. The live panel is the phase 3 slice: menu, lights, cams, exterior, printer, slice, devices, traffic, agent, radio, soundbar, cync, labels, and settings |
| [docs/devices/govee-h7020.md](docs/devices/govee-h7020.md) | Govee H7020 BLE frames, the probe, the LAN page, the Agent terminal, the host agent socket, and the Rust codec, panel, and broker |
| [docs/devices/cync-bulb.md](docs/devices/cync-bulb.md) | Cync Direct Connect bulb: Wi-Fi (cloud-tethered) plus Telink BLE mesh. Page `/cync`. Codec `host/tallow-cync` (mesh half). Sandbox plan in the note. The live panel was not restarted |
| [docs/devices/brother-pt-d600.md](docs/devices/brother-pt-d600.md) | Brother PT-D600 label printer on this host's USB (`04f9:2074`). No Wi-Fi. Page `/labels`. Codec `host/tallow-ptouch`. `tools/setup_pt_d600.sh` is written and not run. The live panel was not restarted |
| [docs/devices/keyestudio-mb0200-s3-cam.md](docs/devices/keyestudio-mb0200-s3-cam.md) | MB0200 S3 CAM node board: pins, first flash, the cams page, and the Rust image |
| [docs/devices/esp32-devkit.md](docs/devices/esp32-devkit.md) | Classic ESP32 devkits: the two mesh boards, flash, and the way back to ESPHome |
| [docs/devices/klipsch-flexus-core-100.md](docs/devices/klipsch-flexus-core-100.md) | Klipsch Flexus Core 100: 2026-11-02 GATT fingerprint (`tools/klipsch_ble.py`). `/soundbar` uses the 2026-11-30 remote listen. [Prior art](docs/devices/klipsch-flexus-core-100.md#prior-art-2026-11-30). No Wi-Fi |
| [docs/devices/hermes-1-rtl-sdr.md](docs/devices/hermes-1-rtl-sdr.md) | RTL-SDR on hermes-1, panel page `/sdr`. The dongle is not on this host. Receive-only ssh to a jailed broker |
| [docs/devices/creality-ender3-v422.md](docs/devices/creality-ender3-v422.md) | Creality Ender 3, V4.2.2, GD32F303, Klipper on a Pi 4 (`tallow-printer`, LAN satellite). [This unit](docs/devices/creality-ender3-v422.md#this-unit), the host check, the MCU image (built, not flashed), and [Config](docs/devices/creality-ender3-v422.md#config) (`validate` built; `printer.cfg` not written) are in that note. Plan: [docs/plans/2026-11-18-ender3-klipper/README.md](docs/plans/2026-11-18-ender3-klipper/README.md) |
| [docs/devices/epaper-bt-node.md](docs/devices/epaper-bt-node.md) | Seeed XIAO ESP32-S3 and a LAFVIN 1.54" e-paper module, beside a Bluetooth receiver. Scaffold only. [Build](docs/devices/epaper-bt-node.md#build). The scaffold was flashed on 2026-11-30. [Audio path](docs/devices/epaper-bt-node.md#audio-path) (`tools/setup_desk_audio.sh`) and [Status path](docs/devices/epaper-bt-node.md#status-path) (`tools/desk_status.py`, `tools/install_desk_bridge.sh`, `tools/tallow-desk-bridge.service`) are written and not run. Nothing was paired. Plan: [docs/plans/2026-11-30-epaper-bt-node/README.md](docs/plans/2026-11-30-epaper-bt-node/README.md) (A1 and B1 done; C1–C4 written and not run; C5 blocked on the U5 paste; next firmware task is B2) |
| [docs/plans/2026-10-31-rust-conversion.md](docs/plans/2026-10-31-rust-conversion.md) | Rust conversion plan: scope, settled decisions, and phases. Tasks are in `docs/plans/rust-conversion/` |
| [docs/plans/rust-conversion/agent-brief.md](docs/plans/rust-conversion/agent-brief.md) | What every model reads before a Rust conversion task |
| [docs/plans/2026-11-02-tree-review/README.md](docs/plans/2026-11-02-tree-review/README.md) | Current fix plan: a review of the uncommitted tree, its findings, and the task order. One task per chunk file. The user's steps are in `user-actions.md` |
| [docs/plans/2026-11-30-epaper-bt-node/README.md](docs/plans/2026-11-30-epaper-bt-node/README.md) | E-paper desk unit. A1 and B1 are done. C1–C4 are written and not run on hardware or a live bus. C5 is blocked on the U5 paste. The next firmware task is B2. `desk-flash` wrote the scaffold on 2026-11-30. The serial log was not read. Nothing was paired. Device note: [epaper-bt-node.md](docs/devices/epaper-bt-node.md) |
| [app/](app/) | Page assets the Rust panel serves: `menu_page.html`, `h7020_page.html`, `cams_page.html`, `devices_page.html`, `traffic_page.html`, `ota_page.html` (`/ota`, linked from `/traffic`; [docs/01](docs/01-bluetooth-server-hardware-and-proxies.md#firmware-update)), `agent_page.html` (`/agent`, the terminal with a top bar, themes and an fpga-eye pane; [govee](docs/devices/govee-h7020.md#agent-page)), `sdr_page.html` (`/sdr`; [RTL-SDR](docs/devices/hermes-1-rtl-sdr.md)), `soundbar_page.html` (`/soundbar`; [Flexus](docs/devices/klipsch-flexus-core-100.md#panel)), `cync_page.html` (`/cync`; [Cync](docs/devices/cync-bulb.md)), `labels_page.html` (`/labels`; [PT-D600](docs/devices/brother-pt-d600.md)), `slice_page.html` (`/slice`; [guide](printer/ender3/slicer.md)), `settings_page.html`, `panel.css`, and `vendor/` (vis-timeline for `/traffic`; xterm 6, its WebGL addon and JetBrains Mono for `/agent`; Radio Receiver for `/sdr`, recorded in `VERSIONS.tsv`). HTTP contract: `tools/tests/panel_contract.py` |
| [archive/](archive/) | Retired Python panel, broker, H7020 probe, mesh host, tests, and ESPHome firmware. Historical reference only; do not import from it |
| [firmware/cam-hal/](firmware/cam-hal/) | OV3660 driver for the MB0200 (`tallow-cam-hal`, esp32-camera 2.1.7). The station image depends on it. Pins and frame settings: [device note](docs/devices/keyestudio-mb0200-s3-cam.md#rust-image) |
| [firmware/desk-core/](firmware/desk-core/) | Host-testable desk logic (`tallow-desk-core`). One test. The other modules are empty. `tools/mesh.sh desk-check`. No ESP dependency. [Build](docs/devices/epaper-bt-node.md#build) |
| [firmware/desk/](firmware/desk/) | Rust desk image `tallow-desk` for the Seeed XIAO ESP32-S3. Scaffold: prints its name and the free heap. Bluetooth off. No mesh key. `tools/mesh.sh desk-build`, `desk-size`, and `desk-flash` (the flash ran once on 2026-11-30). `target/` is gitignored. [Build](docs/devices/epaper-bt-node.md#build) |
| [firmware/cam/](firmware/cam/) | Rust cam image `tallow-cam` for the MB0200 (ESP32-S3). The camera driver is [`firmware/cam-hal`](firmware/cam-hal/); `firmware/cam/src/bindings.h` is the bindings header. ESP-NOW leaf on the mesh key when `tallow-iot` is on channel 1; video stays on Wi-Fi. `tools/mesh.sh cam-build`, `cam-size`, `cam-image`, `cam-flash`, `cam-backup`, `cam-frame`, `cam-push`, `cam-yield`, `cam-role`, `idf-s3`, and `idf-flash`. A modem-sleep image was flashed on 2026-11-02. The 2026-11-06 leaf flash and the 24576 image are in the [device note](docs/devices/keyestudio-mb0200-s3-cam.md#esp-now-leaf). The evening `cam-push` is in the [device note](docs/devices/keyestudio-mb0200-s3-cam.md#signed-push). `target/`, `.embuild/`, and `sdkconfig` are gitignored. Layout, the leaf, and size: [device note](docs/devices/keyestudio-mb0200-s3-cam.md#rust-image) |
| [firmware/mesh/](firmware/mesh/) | Rust mesh: `core/` (`no_std` logic and tests; frame bytes in [`core/README.md`](firmware/mesh/core/README.md)), `node/` (ESP-IDF firmware), `boards.tsv` (known boards: `usb_path` is where the chip was last read, and a USB MAC names the chip; read by `tools/mesh.sh ports`, which opens no port; `tools/fleetd.sh` rewrites it from the chip when it runs; [docs/01](docs/01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)), `devices.jsonl` (catalog for `tools/fleetd.sh` and `tools/sync_panel_cams.py`; the same rewrite; the learned rows are in [docs/01](docs/01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh); name, chip, USB path, and Wi-Fi MAC match; `push_ok` is false; cam rows on the panel: [device note](docs/devices/keyestudio-mb0200-s3-cam.md#catalog-sync)), `ota.pub` (OTA public key). `mesh.key`, `ota.key`, `target/`, `.embuild/`, `.cache/`, and `sdkconfig` are gitignored |
| [host/](host/) | Cargo workspace. `tallowd` shares `tallow-mesh-core` with the firmware. Its `run` is the mesh host end (a root board on `--port`, the host's Bluetooth adapter on `--bluez`, or both; `src/local.rs` is the adapter scanner) and its `panel` is the live LAN panel; the serial link is `src/link.rs`. `src/traffic.rs` is the sighting log beside the map, and `src/cluster.rs` joins rotating addresses in that log ([docs/01](docs/01-bluetooth-server-hardware-and-proxies.md#traffic-log)). `tallowd ota` (`src/ota.rs`) reads the map and, unless `--target` names one id, sends one signed image to each node that is behind, one at a time. It opens the root port only then, and has not been run. The panel page `/ota` always passes `--target` ([docs/01](docs/01-bluetooth-server-hardware-and-proxies.md#firmware-update)). `tallow-govee` is the H7020 codec, `tallow-cync` is the Cync codec ([Cync](docs/devices/cync-bulb.md)), `tallow-ptouch` is the PT-D600 codec ([PT-D600](docs/devices/brother-pt-d600.md)), and `tallow-broker` is the agent broker. It forwards `GET /api/traffic/live`, `/hour`, `/day`, and `/week`, and `POST /api/traffic/alias` ([docs/01](docs/01-bluetooth-server-hardware-and-proxies.md#traffic-log)). `/agent` is not on that allowlist ([govee](docs/devices/govee-h7020.md#agent-page)). `/soundbar` is not on it either (`src/panel/soundbar.rs`; [Flexus](docs/devices/klipsch-flexus-core-100.md#panel)). `/cync` is not on it either (`src/panel/cync.rs`; [Cync](docs/devices/cync-bulb.md)). `/labels` is not on it either (`src/panel/labels.rs`; [PT-D600](docs/devices/brother-pt-d600.md)). `src/panel/sdr.rs` is the `/sdr` link to the RTL-SDR on hermes-1 ([device note](docs/devices/hermes-1-rtl-sdr.md)). Its user unit is installed. `tools/deploy_panel.sh` installs the live copies ([govee](docs/devices/govee-h7020.md#rust-panel-tallowd-panel)). The panel has to run as that same user, because a root panel locks the `0600` socket. `host/target/` is gitignored |
| [AGENTS.md](AGENTS.md) | Instructions for future AI coding agents |
| [.cursor/skills/improve-repo-docs/SKILL.md](.cursor/skills/improve-repo-docs/SKILL.md) | Reconcile docs with the tree. Ledger: `.cursor/docs-ledger.json`. The docs pass is by hand |
| [.cursor/skills/](.cursor/skills/) | The one agent-config tree (skills, plugins, rules, hooks, `mcp.json`). Other harnesses read it through symlinks: `.agents/skills`, `.agents/plugins`, `.claude/skills`, `CLAUDE.md` (to `AGENTS.md`), and `.mcp.json` (to `.cursor/mcp.json`). Copied agent skills. Caveman: 22 from [JuliusBrussee/caveman](https://github.com/JuliusBrussee/caveman) (voice, commit, review, compress, learn, and workflow helpers), plus `megacave` (Classical Chinese voice) and `ultracave` (maximum compression), which are untracked and not yet in the lock file. Refresh: `npx skills add JuliusBrussee/caveman -a cursor --skill '*' --copy -y`. Rust security skills live in the same directory: `zeroize-audit`, `constant-time-analysis`, `differential-review`, `rust-review`, and `rust-best-practices`. Lock file: [skills-lock.json](skills-lock.json), which pins the Trail of Bits commit and records a hash for each other skill. Inventory and the Rust refresh: [AGENTS.md](AGENTS.md) |
| [.cursor/plugins/](.cursor/plugins/) | Unmodified Trail of Bits plugins those skills call: `rust-review`, `constant-time-analysis`, `differential-review`, `insecure-defaults` (no `SKILL.md` upstream), and `LICENSE`. Cursor entries: [.cursor/skills/rust-review-cursor/SKILL.md](.cursor/skills/rust-review-cursor/SKILL.md) and [.cursor/skills/insecure-defaults/SKILL.md](.cursor/skills/insecure-defaults/SKILL.md). Inventory: [AGENTS.md](AGENTS.md). Review output `.rust-review-results/` is gitignored. No audit has been run |
| [.cursor/mcp.json](.cursor/mcp.json) | Project-scoped REA MCP registration for Cursor |
| [printer/ender3/](printer/ender3/) | Ender 3 config for the `tallow-printer` Pi. `host.env` has the address, SSH user, Klipper commit, and `PRINTER_SERIAL` ([Host](docs/devices/creality-ender3-v422.md#host)). Machine, probe, network, and slicer are in [MEASURED.md](printer/ender3/MEASURED.md). [printer/pi/harden.sh](printer/pi/harden.sh) is the lockdown the user runs on the Pi. [printer/pi/timelapse.sh](printer/pi/timelapse.sh) and [timelapse.py](printer/pi/timelapse.py) record a USB-cam timelapse on the Pi while a print is active ([Printer cam](docs/devices/creality-ender3-v422.md#printer-cam)). `tools/printer.sh status` exits 0 ([Host](docs/devices/creality-ender3-v422.md#host)). `tools/printer.sh fw-fetch` copies the MCU build ([Firmware build](docs/devices/creality-ender3-v422.md#firmware-build)). `validate`, `push`, and `pull` are built ([README](printer/ender3/README.md), [Config](docs/devices/creality-ender3-v422.md#config)). `printer.cfg` is not written. No board was flashed. |
| [tools/](tools/) | Clone script, Fedora RE toolchain, IoT access point, Bluetooth seed, mesh wrapper, desk image (`desk-check`, `desk-build`, `desk-size`, `desk-flash`; [e-paper](docs/devices/epaper-bt-node.md#build)), desk host path (`setup_desk_audio.sh`, `desk_status.py`, `install_desk_bridge.sh`, `tallow-desk-bridge.service`; written, not run; [audio](docs/devices/epaper-bt-node.md#audio-path), [status](docs/devices/epaper-bt-node.md#status-path)), hand-started USB flasher (`fleetd.sh`, `fleet_catalog.py`; `tools/mesh.sh identify`), catalog cam sync (`sync_panel_cams.py`; `tools/mesh.sh cams`), fleet status (`fleet_status.py`; `tools/mesh.sh fleet`), the bench (`mesh_bench.py`), mutation tests (`tools/mesh.sh mutants`), the printer command (`printer.sh` `validate`, `push`, `pull`, `status`, and `fw-fetch`; `clear_nozzle.sh`; `slice_stl.py` ([guide](printer/ender3/slicer.md)); `klipper-validate.Dockerfile`; [Ender 3](docs/devices/creality-ender3-v422.md), [Clear a clog](docs/devices/creality-ender3-v422.md#clear-a-clog)), the agent stats TUI (`agent_stats.py`; [govee](docs/devices/govee-h7020.md#agent-page)), the radio page bundle (`tools/radio/build.mjs`; [RTL-SDR](docs/devices/hermes-1-rtl-sdr.md)), the Flexus link (`klipsch_ble.py serve` for `/soundbar`; [device note](docs/devices/klipsch-flexus-core-100.md#panel)), the PT-D600 udev script (`setup_pt_d600.sh`; written, not run; [PT-D600](docs/devices/brother-pt-d600.md)), the Rust host setup (`setup_mesh_host.sh`, `tallowd.service`, `rust-host.Dockerfile`), the panel and broker install (`deploy_panel.sh`, `tallow-panel.service`, `tallow-panel-broker-rust.service`; [govee](docs/devices/govee-h7020.md#rust-panel-tallowd-panel)), serial monitor (`mesh_monitor.py`), discovery / snoop parsers |
| `references/` | Shallow clones (not committed; see catalog below). `references/vendor/` is copied by hand |

## Hardware stance (summary)

For “open a web app from any device on my network”:

1. **ESP32 mesh nodes** hear the house today. Control is not built. **ESP32 Ethernet/PoE Bluetooth proxies** near the lights remain the known route to GATT at a distance, and they are not wired.
2. Keep one **CSR8510 Class 1 USB adapter** (Feasycom FSC-BP119 / Sena UD100) on the server for nearby devices and RE work.
3. Put Wi-Fi lights on a **no-WAN IoT VLAN**; only the controller may talk to them.

Details: [docs/01](docs/01-bluetooth-server-hardware-and-proxies.md).

## Reference catalog

Shallow-cloned by `./tools/clone_references.sh` into `references/`:

### BLE stack (`references/ble-stack/`)

| Repo | Role |
| --- | --- |
| [hbldh/bleak](https://github.com/hbldh/bleak) | Async Python BLE client (BlueZ) |
| [google/bumble](https://github.com/google/bumble) | Full Python BT stack; raw ATT/HCI |
| [Bluetooth-Devices/habluetooth](https://github.com/Bluetooth-Devices/habluetooth) | Multi-adapter / proxy HA Bluetooth manager |
| [Bluetooth-Devices/bleak-esphome](https://github.com/Bluetooth-Devices/bleak-esphome) | bleak over ESPHome Bluetooth proxy |

### BLE light protocols (`references/protocols-ble/`)

| Repo | Role |
| --- | --- |
| [Bluetooth-Devices/led-ble](https://github.com/Bluetooth-Devices/led-ble) | Triones / LEDBLE / HappyLighting family |
| [dave-code-ruiz/elkbledom](https://github.com/dave-code-ruiz/elkbledom) | ELK-BLEDOM / Lotus Lantern / MELK |
| [8none1/lednetwf_ble](https://github.com/8none1/lednetwf_ble) | Zengge LEDnetWF |
| [rabidpaperclip/magichome2-ble](https://github.com/rabidpaperclip/magichome2-ble) | MagicHome2 / Surplife BLE |
| [teh-hippo/ha-govee-led-ble](https://github.com/teh-hippo/ha-govee-led-ble) tag `v7.14.0-rc.2.h7020` | Govee H7020 BLE codec. The clone script unpacks `generated_protocol/` from the release zip. `host/tallow-govee` is checked against it |

### Wi-Fi light protocols (`references/protocols-wifi/`)

| Repo | Role |
| --- | --- |
| [jasonacox/tinytuya](https://github.com/jasonacox/tinytuya) | Tuya local LAN (+ BLE helpers) |
| [python-kasa/python-kasa](https://github.com/python-kasa/python-kasa) | TP-Link Kasa / Tapo |
| [Danielhiversen/flux_led](https://github.com/Danielhiversen/flux_led) | MagicHome / Flux LED (TCP 5577) |
| [wez/govee2mqtt](https://github.com/wez/govee2mqtt) | Govee LAN and cloud for SKUs on Govee's LAN list. No BLE driver |

### Firmware liberation (`references/firmware-liberation/`)

| Repo | Role |
| --- | --- |
| [tuya-cloudcutter/tuya-cloudcutter](https://github.com/tuya-cloudcutter/tuya-cloudcutter) | OTA cloud-cut + flash BK7231 |
| [openshwprojects/OpenBK7231T_App](https://github.com/openshwprojects/OpenBK7231T_App) | OpenBeken replacement firmware |

### AI reverse-engineering bridges (`references/re-tooling/`)

| Repo | Role |
| --- | --- |
| [morluto/rea](https://github.com/morluto/rea) | **Primary** — REA MCP/CLI (Android/JADX, Ghidra, ADB, Frida, tshark, firmware) |
| [LaurieWired/GhidraMCP](https://github.com/LaurieWired/GhidraMCP) | Fallback Ghidra ↔ MCP |
| [zinja-coder/jadx-ai-mcp](https://github.com/zinja-coder/jadx-ai-mcp) | Fallback JADX ↔ MCP for APK analysis |

Host deps: `./tools/install_re_toolchain_fedora.sh`. Cursor loads REA via [`.cursor/mcp.json`](.cursor/mcp.json).

### Rust libraries (`references/rust/`)

The libraries the [Rust conversion](docs/plans/2026-10-31-rust-conversion.md) builds on.

| Repo | Role |
| --- | --- |
| [esp-rs/esp-idf](https://github.com/esp-rs/esp-idf) | `esp-idf-svc`, `esp-idf-hal`, and `esp-idf-sys`, moved here from their archived repos. Cloned as `esp-rs-esp-idf` |
| [bluez/bluer](https://github.com/bluez/bluer) | BlueZ from Rust, for the host's own radio |

### Presence (`references/presence/`)

Prior art for rooms and rotating addresses.

| Repo | Role |
| --- | --- |
| [ESPresense/ESPresense](https://github.com/ESPresense/ESPresense) | ESP32 room presence nodes |
| [agittins/bermuda](https://github.com/agittins/bermuda) | BLE trilateration in Home Assistant |
| [DerekSeaman/irk-capture](https://github.com/DerekSeaman/irk-capture) | ESPHome package that captures Apple and Android IRKs |

### SDR (`references/sdr/`)

The `/sdr` page. Behaviour: [docs/devices/hermes-1-rtl-sdr.md](docs/devices/hermes-1-rtl-sdr.md).

| Repo | Role |
| --- | --- |
| [jtarrio/radioreceiver](https://github.com/jtarrio/radioreceiver) | Browser receiver UI. `tools/radio/build.mjs` bundles it into `app/vendor/radioreceiver.js` |
| [jtarrio/webrtlsdr](https://github.com/jtarrio/webrtlsdr) | Browser RTL-SDR library that bundle uses. Apache-2.0 |

## Next research round

1. Inventory every owned light (name, MAC/IP, app, chip if known).
2. Match against [docs/03](docs/03-known-light-protocols-matrix.md) or run the RE playbook.
3. Isolate or flash Wi-Fi units ([docs/04](docs/04-firmware-liberation-and-network-isolation.md)).
4. Inventory, groups, control, and proxies still follow [docs/05](docs/05-target-webapp-architecture.md). The H7020 page already has catalogue scenes, bulb paints, sequences, host schedules, and a host-only agent socket.

## Legal / ethics

Reverse-engineer and flash **hardware you own**. Do not attack others’ devices or redistribute proprietary firmware/APKs in this repo (captures and APKs are gitignored).
