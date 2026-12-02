# Cync bulb

GE Lighting Cync bulb. **It has Wi-Fi.** An earlier version of this note said it did not; that was wrong. It is a Direct Connect bulb: a Wi-Fi + BLE combo part whose Wi-Fi side holds a TLS TCP connection to Cync's cloud and bridges it into the Telink BLE mesh. Advertised name `368574F913A0F17C`, BLE address `78:6d:eb:1f:f0:3e`, company id `0x0211`. On 2026-12-01 it was on the house LAN at `192.168.86.53` (Wi-Fi MAC `78:6d:eb:1f:f0:2e`, OUI GE Lighting). It has no association on `tallow-iot`.

## This unit

| Field | Value |
| --- | --- |
| Advertised name | `368574F913A0F17C` |
| BLE address | `78:6d:eb:1f:f0:3e` |
| Wi-Fi MAC | `78:6d:eb:1f:f0:2e` (same OUI, low byte `0x10` below the BLE address) |
| House LAN address | `192.168.86.53` (2026-12-01; answers ping, about 5–20 ms) |
| Open TCP ports | None of 80, 443, 8080, 8883, 9999, 5577, 6668, 38899, 4003, 4001, 10000, 55443, 23778, 23779. It dials out; it does not listen |
| Vendor | Telink BLE mesh, company id `0x0211`; Wi-Fi side GE Lighting |
| Radio | Seed adapter, Realtek combo USB `0bda:d723` |

How the Wi-Fi side was found: a ping sweep of `192.168.86.0/24` filled the neighbor table, and one row shared the bulb's OUI. The seed radio did not hear the bulb. The TP-Link UB500 (USB `2357:0604`) heard it at about −78 dBm. A GATT connect earlier that day timed out. A later scan on both adapters did not see it (a bulb already connected over BLE stops advertising). The page has not turned the bulb on.

## Why the panel could not drive it before

`host/tallow-cync` was the BLE-mesh half only, and its fallback mesh name `telink_mesh1` / password `123` is the *factory* pair, which an unpaired bulb accepts. This bulb is paired to an account (its advertised name is a mesh name, not `telink_mesh1`), so that pair is refused. The Wi-Fi side was not spoken at all.

## Sandbox

Built 2026-12-01 and **not yet run against the bulb**. The network side is up and checked. The bulb has not been reset, so nothing below the "Network" step has seen a real frame from it. Prior art is [`Proxy-alt/cync-lan`](https://github.com/Proxy-alt/cync-lan), cloned to `references/protocols-wifi/cync-lan` (pinned in `tools/references.lock`); its protocol library was read as source from PyPI (`cync-lan` 0.16.2) and not run.

There is no local server on the bulb (the vendor SDK's UDP `5987` is not open on the hardware, per that project's sweep of 46 devices). The only local route to the Wi-Fi side is to be the server it dials. The bulb resolves the vendor's cloud names, opens TLS 1.2 to port `23779` (it accepts a self-signed certificate; the project's `SECURITY.md` says so), and sends a `0x23` auth frame. We ack it, ask for its node list, and then carry mesh commands in `0x73` frames.

### Network

`tools/cync_sandbox.sh up` (ran 2026-12-01; `status` and `down` also exist). It uses four commands added to `tools/setup_iot_ap.sh`:

| Step | What it does | Checked |
| --- | --- | --- |
| `allow 78:6d:eb:1f:f0:2e` | the bulb's Wi-Fi MAC may associate | hostapd reloaded; the 2 stations on the AP were not dropped |
| `reserve … 10.87.0.30` | the bulb is held to one address | reserved |
| `redirect gelighting.com`, `redirect xlink.cn` (to `10.87.0.1`) | those names, and their subdomains, answer this host; every other name still answers `0.0.0.0` | `cm.gelighting.com`, `cm-sec.gelighting.com`, `cm.xlink.cn` answered `10.87.0.1`; `example.com` answered `0.0.0.0` |
| `host-port 10.87.0.30 23779` | a zone rich rule: that one address may open that one TCP port on this host | the rule is the only rich rule on the zone; `up` keeps it |

A redirect can name only the AP's own address, and `host-port` only a node address and a port above 1023, so neither can open a path to the LAN or the internet. The names are the two families the reference project redirects. Read the real list from dnsmasq's log on first join and fix `DOMAINS` in `tools/cync_sandbox.sh` if the bulb asks for another.

`tools/cync_tls_front.py` (user unit `tallow-cync-tls.service`, written by `cync_sandbox.sh up`) listens on `10.87.0.1:23779` and pipes the plain bytes to `127.0.0.1:23778`. Its certificate is in `secrets/cync/tls/`. Test: `tools/tests/test_cync_tls_front.py`.

### Stand-in cloud

`host/tallowd/src/panel/cync_cloud.rs`, started by `tallowd panel` on `127.0.0.1:23778` (not in a preview). It answers `0x23`, `0xc3`, `0xd3`, `0x43`, `0x73`, and `0x83`; sends the control request and a node-list request after the auth; and keeps the nodes the bulb reports. The first node in the first list is taken to be the bulb itself, and commands go to that node. Every frame in both directions goes to `data/cync/frames.log` and the last 40 show on the page. The frame layout is `host/tallow-cync/src/xlink.rs`; its tests include a power-on and a node-list page captured from a real bulb by the reference project.

### Provisioning (needs the reset)

The bulb must be factory-reset first. Cync's published reset is to switch the bulb on and off five times (some guides say one second each), and it then blinks; Cync's [support article](https://cyncsupport.gelighting.com/s/article/resetting-light-bulbs) has the exact steps and alternates. The bulb then advertises `telink_mesh1`.

```bash
host/target/release/tallowd cync scan                          # read the bulb's manufacturer bytes
host/target/release/tallowd cync provision --address 78:6d:eb:1f:f0:3e --device-type N --adapter hciN
```

`provision` takes the mesh name and password from `secrets/cync/mesh.toml` (made once, mode 0600, with random values) and the SSID and passphrase from `secrets/iot-ap/`, so none is a command-line argument. It joins the bulb to our mesh, reconnects with that mesh, and sends the Wi-Fi hand-off in 8-byte chunks. The command has no acknowledgement, so success is the bulb appearing on the AP and dialling in. `--device-type` is the vendor's device-type byte; where it sits in the advertisement is not documented, so it is read from the scan once the bulb is reset.

Bytes: `host/tallow-cync/src/provision.rs`. Its credential-write vectors were computed by a separate script that follows the reference's written algorithm; the reference library itself was not run.

### Page

`/cync` now takes colour (`{"rgb":[r,g,b]}` or `"#rrggbb"`) and a run mode (`{"effect":"fireworks"}`, from `xlink::EFFECTS`) as well as power, brightness, and white, and shows the Wi-Fi link and recent frames. `GET /api/cync/lan` reports the link and always answers. With the bulb connected the page uses Wi-Fi; otherwise it falls back to Bluetooth as before.

## Features

Wired: power, brightness, white, colour, and 23 run modes (static, light shows, music shows, reveal, multicolor). Documented by the reference and not wired: fine brightness with a fade (`0xE2` sub-command `0x08`), groups (`0xD7`), scenes (`0x8E`), schedules and routines, per-node settings, and firmware version (`0x83`). None of it has been tried on this unit. Hexagon-tile and thermostat commands do not apply to a bulb.

## Radio

The link uses the seed adapter through `tallow_govee::ble::seed_adapter`. That is the Bluetooth controller on the Realtek combo, the same stick as the `tallow-iot` access point ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#this-host)). It connects only when `secrets/iot-ble/accept_macs` lists `78:6d:eb:1f:f0:3e`. The file is gitignored, mode `0600`, and lists that MAC. The page opens this adapter. On 2026-12-01 the UB500 heard the bulb. `tools/setup_desk_audio.sh` is the script that selects the UB500 ([Audio path](epaper-bt-node.md#audio-path)).

## Panel

`/cync`. Menu tile Cync (`app/menu_page.html`). Page `app/cync_page.html`. `GET /api/cync` and `POST /api/cync`.

The house LAN cookie can see the page and the API. `GET /cync` without a cookie is 303 to `/login`. `GET /api/cync` and `POST /api/cync` without a cookie are 401 `{"detail":"login"}`. The agent socket answers 404 `{"detail":"not found"}` for the page and both API methods. The broker allowlist was not extended, so the guest does not get this page.

A preview leaves the link unset (`host/tallowd/src/panel/mod.rs` calls `with_cync` only when it is not a preview). `GET` and `POST /api/cync` on a preview are 404 `the cync bulb is not set up`. A preview never reads `secrets/`.

The real panel builds the link there. The link is `host/tallowd/src/panel/cync.rs`. The codec is `host/tallow-cync`.

A bulb missing from the allow list is 403. A radio, link, or mesh-name failure is 502. `POST` sends one of `power` (true or false), `brightness` (0–100), or `temperature` (0–100).

The live panel binary was not restarted. `tools/deploy_panel.sh` was not run.

## Mesh name

`secrets/cync/mesh.toml` is absent. The link then uses the Telink factory name `telink_mesh1` and password `123`, the published factory pair. A file at that path has to be mode `0600`, and the link uses that file instead. The path is gitignored with `secrets/`.

## Commands

`host/tallow-cync`. The bytes follow `google/python-dimond`: one AES-128-ECB block, with the key and the block reversed on the way in and the ciphertext reversed on the way out. A command is a sealed 20-byte packet. The codec opens no socket and no adapter.

| Command | Opcode | Data |
| --- | --- | --- |
| Power | `0xD0` | `1` or `0` |
| Brightness | `0xD2` | level 0–100 |
| White | `0xE2` | `0x05`, then the level |
| Status | `0xDA` | empty. A notification opens to opcode `0xDC` |

| Role | UUID |
| --- | --- |
| Pair | `00010203-0405-0607-0809-0a0b0c0d1914` |
| Control | `00010203-0405-0607-0809-0a0b0c0d1912` |
| Notify | `00010203-0405-0607-0809-0a0b0c0d1911` |

The crate's unit tests match `google/python-dimond`, including the published factory pairing constant. That repository is not in `tools/references.lock`.

## Tests

`host/tallow-cync` unit tests. Panel tests `the_cync_page_sets_power_and_stays_off_the_agent_socket` and `a_cync_bulb_off_the_allow_list_is_refused` in `host/tallowd/src/panel/tests.rs`. `cargo clippy --all-targets -- -D warnings` passed in the host image. `tools/tests/panel_contract.py` does not call these routes.
