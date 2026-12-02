# Govee H7020

Outdoor bulb string. Each string is 15 RGBIC bulbs, and the control box can be set for one or two strings. This unit is one string. It speaks BLE. It is absent from Govee's LAN API product list, so it does not belong on the isolated access point.

## This unit

| Field | Value |
| --- | --- |
| Advertised name | `Govee_H7020_3E4A` |
| BLE address | `C5:38:30:33:3E:4A` |
| Pact | 1 / code 1 |
| Firmware | `1.00.14` |
| Hardware | `3.01.01` |
| Configured strings | 1 |
| Encryption | clear in the advertisement |

The address is a static-random Bluetooth address. It is not the Wi-Fi station MAC. The host seed is the combo on the access-point stick ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#this-host)). On the night this note was written the index was `hci0` (TP-Link UB500, USB `2357:0604`), and `hci1` was the blocked Realtek combo.

Advertisement manufacturer id `34818` (`0x8802`), payload `ec00010101`. The pinned codec reads that as pact 1 / code 1 with the encryption flag clear.

## GATT

| Role | UUID |
| --- | --- |
| Light service | `00010203-0405-0607-0809-0a0b0c0d1910` |
| Write | `00010203-0405-0607-0809-0a0b0c0d2b11` |
| Notify | `00010203-0405-0607-0809-0a0b0c0d2b10` |

A second service, `02f00000-0000-0000-0000-00000000fe00`, is present. The probe does not write it.

The box accepts one central. Close Govee Home before connecting.

## Frames that moved this box

Codec: `references/protocols-ble/ha-govee-led-ble` tag `v7.14.0-rc.2.h7020`. The Rust codec is `host/tallow-govee`. The Python probe (`archive/tools/govee_h7020.py`) called that tree and did not copy the frames. It is archived and no longer in the tree's tools or checks; the command below is kept as the record of the 2026-10-27 writes. That probe still looks up USB `2357:0604` and falls back to `hci0`.

```bash
.venv/bin/python archive/tools/govee_h7020.py
```

That command reads pact, firmware, hardware, and string count, then sends power on, brightness 100, solid red, and power off. `--strings 2` widens the color mask for a second string of 15. `identify` stops after the reads.

On 2026-10-27 the live box answered the three reads, then accepted these writes for one string. The red hold was 4 seconds.

| Command | Frame |
| --- | --- |
| Power on | `3301010000000000000000000000000000000033` |
| Brightness 100 | `3304640000000000000000000000000000000053` |
| Red, 15 bulbs | `33051501ff00000000000000ff7f00000000005d` |
| Power off | `3301000000000000000000000000000000000032` |

The red frame's mask is `ff7f0000` (the low 15 bits). Direct RGB bytes are `ff0000`. That hold showed red on the string.

Pact 1/code 1 and pact 2/code 1 are the codec's color profiles. Any other pact stops the probe after the identity read.

## LAN page

`tallowd panel` (`host/tallowd/src/panel/`) is the tallow LAN panel. The Python panel, `archive/app/h7020_panel.py`, is retired; the sections below that describe its page were written against it and the Rust panel passes the same HTTP contract. With the cookie, `/` is a menu; this box's page is `/lights`. The other entries are Cync ([device note](cync-bulb.md)), the Flexus bar ([device note](klipsch-flexus-core-100.md#panel)), Labels ([PT-D600](brother-pt-d600.md)), the cameras app, Exterior, the printer cam ([Printer cam](keyestudio-mb0200-s3-cam.md#printer-cam)), Slice ([guide](../../printer/ender3/slicer.md)), Devices, Traffic ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#traffic-log)), Agent ([Agent page](#agent-page)), Radio ([RTL-SDR](hermes-1-rtl-sdr.md)), and Settings ([keyestudio-mb0200-s3-cam.md](keyestudio-mb0200-s3-cam.md#cams-page)). The panel builds packets with `host/tallow-govee` and does not copy frames. It holds one GATT session on the host seed ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#this-host)). Slider writes keep only the latest color or brightness. A scene upload or a bulb paint is a list of packets and goes out in that order. The phone app cannot connect while that process is running. The box drops an idle central after about ten seconds, so the page re-reads power to keep the link. The picker sends RGB through `build_color_rgb`.

The page also lists the codec's 51 catalogue scenes, grouped as Natural, Life, Emotion, and Festival. A saved pattern is one of those scenes, a paint of bulb groups, or a sequence of scenes and paints. Paint groups use bulb numbers starting at 1. A bulb belongs to one group, and each group goes out as its own packet. A sequence has at most 32 steps. Each step holds for at least one second. This process plays the steps, and it loops when the pattern sets repeat. A color, a power change, a scene, or a paint stops that playback.

A schedule names weekdays and a local `HH:MM`. Its action is a saved pattern, a catalogue scene, or power off. Schedules stay on this page. Each saved row has Turn off or Turn on, which PUTs that same schedule with `enabled` flipped. A disabled row is shown with `(off)`. The page clock runs in this process, so a second program never opens another GATT connection. Each enabled slot fires once on a matching weekday, when it is the latest one already due; a disabled slot does not fire. A start later in the day applies only the latest slot from the past 12 hours. Saving from the form sends `enabled: true`. `tools/tests/schedule_off_harness.js` checks the `(off)` label and that PUT; its only caller, `test_h7020_library.py`, is archived, so nothing runs it now. Saved patterns and schedules are `data/panel/patterns.json` and `data/panel/schedules.json`. Power, brightness, color, scene, paint, and applying a pattern share a limit of about 30 calls a minute.

DIY memory, music modes, and Kelvin are not on this page. The codec has them. Those writes are not qualified on this firmware, and a DIY upload needs a disposable slot on the box.

The live panel is the user unit in [Rust panel](#rust-panel-tallowd-panel). These flags, from `host/tallowd/src/panel/setup.rs`, match the Python panel's. A preview is still a release binary:

```bash
host/target/release/tallowd panel --preview
host/target/release/tallowd panel --preview --password-file /tmp/panel-preview-password
host/target/release/tallowd panel --preview --data-dir /tmp/panel-data --agents-file /tmp/panel-agents.json
```

The process prints `Panel http://<house-lan>:8765/`, the agent socket path, and the cam count. If the BLE connect fails at startup, it logs `Connect failed (...)`, keeps retrying as after a dropped link, and stays up; the light routes answer 503 `disconnected` until the box answers. It binds the default-route source when that address is outside `10.87.0.0/24`, and it refuses `0.0.0.0` and the IoT access point. `--preview` binds only `127.0.0.1` and does not open BLE. Closing it skips `stop_notify` when there is no BLE client. Its library is `data/panel-preview/` and its socket is `data/panel-preview/agent.sock`, so a click-through does not change the live patterns. The password is one line in `secrets/panel/password` (mode `0600`). `--password-file` reads a throwaway password instead, for contract tests, with the same one-line and `0600` checks. `--data-dir DIR` uses `DIR` in place of `data/panel-preview/`: the library, `cams.json`, and `agent.sock` live there. `--agents-file FILE` names the file of agent token hashes. Its default is `agents.json` in the data directory. A preview never reads `secrets/panel/agents.json`, the live token hashes. All three work only with `--preview`: without it the process exits. `data/panel/` and `data/panel-preview/` are mode `0700`.

The contract runs with `.venv/bin/python tools/tests/panel_contract.py`, and `tools/mesh.sh check` runs it. It defaults to `host/target/release/tallowd panel --preview` and always checks `/devices`, `GET /api/mesh/map`, `/traffic`, `/ota`, and `/agent`. It starts its own panels on free ports: one for the checks, and a second that spends the rate limit. Each has a throwaway password, throwaway agent tokens, and a temporary data directory with one seeded cam at `10.87.0.254`, an address no device holds. It reads nothing under `secrets/`, `data/panel/`, or `data/panel-preview/`. `--panel-command` names the panel to start, before the flags above, so another build can pass the same file. The script no longer takes `--base-url`, `--password-file`, `--unix-socket`, or `--rust-only`. Its header lists what it skips.

Bad input is answered, not crashed on. A non-ASCII password or cookie is a failed login, not a 500. Invalid UTF-8 in a JSON body is a 400 `body must be JSON`. A refused camera save answers `cameras: ...` and names no server path.

The live panel is the user unit in [Rust panel](#rust-panel-tallowd-panel), the same user that runs the broker. The Python panel is archived. A root panel locks the broker out: `data/panel/` is mode `0700` and `agent.sock` is mode `0600`, so a socket owned by root answers the broker `503` `panel socket unavailable`.

`GET /` without a cookie is 200 and the login form (`text/html; charset=utf-8`). `GET /lights`, `GET /cams`, `GET /exterior`, `GET /devices`, `GET /traffic`, `GET /ota`, `GET /agent`, `GET /sdr`, `GET /soundbar`, `GET /cync`, `GET /labels`, and `GET /settings` without a cookie are 303 to `/login`. `GET /ota` is the firmware page ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#firmware-update)). `GET /sdr` is the hermes-1 radio ([RTL-SDR](hermes-1-rtl-sdr.md)). `GET /soundbar` is the Flexus page ([device note](klipsch-flexus-core-100.md#panel)). `GET /cync` is the GE bulb ([device note](cync-bulb.md)). `GET /labels` is the PT-D600 page ([device note](brother-pt-d600.md)). `GET /panel.css` is served without a cookie: 200, `text/css; charset=utf-8`, `cache-control: no-cache`. A correct `POST /login` is 303 to `/` and sets `tallow_panel`. The value is HMAC-SHA256, key the password, message `tallow-h7020-panel`. The cookie is HttpOnly, `Max-Age=2592000`, `Path=/`, `SameSite=strict`. `POST /logout`, with or without a cookie, is 303 to `/login` and clears `tallow_panel`. The clear header is `tallow_panel=""` with `Max-Age=0`, `Path=/`, `SameSite=lax`. Logout leaves the password file alone. Cam route statuses are in [keyestudio-mb0200-s3-cam.md](keyestudio-mb0200-s3-cam.md#routes).

A catalogue scene, a paint, and a sequence have not been sent to this string from the page yet. Power, brightness, and the solid red frame above are the writes this unit has shown.

### Rust panel (`tallowd panel`)

`tallowd panel` without `--preview` holds the same BLE link as the Python page did. `host/tallowd/src/panel/session.rs` has the rules: one write queue, a slider keeps its latest value while a write is in flight, a script goes out whole and in order, writes are paced 0.2 s apart, a power read goes out after 4 s idle, and a dropped link is dialled again after 2 s. `host/tallowd/src/panel/bluez.rs` is the BlueZ transport over `bluer`. It opens the adapter named by `host/tallowd/src/panel/mod.rs`, which calls `tallow_govee::ble::seed_adapter` unless `--adapter` is set ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#this-host)). Refusals and failure text match the Python.

Only one process may hold the box. Run it as the broker user, not as root. The login must be in the `dialout` group. A user service does not receive that group on its own; the unit adds it with `sg dialout`, and the mesh child inherits it. The checkout must be `~/Projects/tallow`.

`tools/deploy_panel.sh` builds the host release (`tools/mesh.sh daemon build`), copies `tallowd` and `tallow-broker` to `host/target/live/` with `mv` so a running process keeps its old inode until the restart, installs two user units, and restarts them. Run it from a login session, not as root. The header of that script is the command source of truth.

```bash
tools/deploy_panel.sh
```

`tools/tallow-panel.service` is the panel unit. `ExecStart` is `/usr/bin/sg dialout -c "%h/Projects/tallow/host/target/live/tallowd panel"`. A systemd user service does not receive the login session's supplementary groups. The root board port (`/dev/ttyUSB0`, and any `ttyUSB` the panel opens) is `root:dialout` mode `0660`. `SupplementaryGroups=dialout` on a user unit fails with status `216/GROUP`. `NoNewPrivileges=true` makes `sg` fail (`setgroups`/`setgid`: Operation not permitted), so this unit does not set `NoNewPrivileges`. `sg dialout` works from a user service only without that setting, and only when the user is already in `dialout`. The panel's `tallowd run` child inherits the group and can open the port. `UMask=0077` stays, so the agent socket stays mode `0600`. The unit sets `Conflicts=tallowd.service` because the panel starts `tallowd run` itself. Leave `tallowd.service` disabled. `tools/deploy_panel.sh` does not run `tools/setup_mesh_host.sh`. That script's udev rule (`uaccess` and `/dev/tallow-root`) does not put the user service in `dialout`.

`tools/tallow-panel-broker-rust.service` starts `%h/Projects/tallow/host/target/live/tallow-broker`, so a later `daemon build` does not replace the running broker binary. The script does not restart the access point. `tallow-iot-dnsmasq` stays with `tools/setup_iot_ap.sh`. That script's `up` retires `tallow-iot-combo-bt-off.service`, `tallow-iot-survey.service`, `tallow-iot-survey.timer`, and `/etc/udev/rules.d/80-tallow-combo-bt.rules`; the `tools/deploy_panel.sh` header no longer lists them as units it leaves running ([docs/04](../04-firmware-liberation-and-network-isolation.md#host-access-point)). It still refuses to run as root, and it still requires this login to be in `dialout` (`id -nG`). A hand-started `tallowd panel` owned by this user is stopped before the user unit starts. Before `systemctl --user enable`, the script stops a transient user unit of the same name, runs `systemctl --user daemon-reload`, then enables the file unit in `~/.config/systemd/user/`. The same check covers `tallow-panel-broker-rust.service`. `systemctl enable` refuses a transient unit, and that name wins over the installed file. The live panel was started with `systemd-run --user --unit=tallow-panel.service`: FragmentPath under `/run/user/<uid>/systemd/transient/`, ExecStart via `sg dialout`. The units start at login. Boot without a login is `loginctl enable-linger`. On 2026-11-04 the user ran `./tools/deploy_panel.sh`. Both installed units were already current, and both services were active. The installed panel unit's `ExecStart` is the `sg dialout` line above. The installed broker unit starts `host/target/live/tallow-broker`.

The Python panel is archived and not meant to run. Code done 2026-10-31. On 2026-11-01 this host's panel is that binary, and its log showed a link. On 2026-11-02 the process on port 8765 (pid 856027) was stopped. On 2026-11-04 `./tools/deploy_panel.sh` stopped the transient `tallow-panel.service` so the file unit could take the name. The live panel is the file unit in `~/.config/systemd/user/tallow-panel.service`. `tools/deploy_panel.sh` has not been run for the combo seed, so that process still serves `host/target/live/tallowd`. The page writes this unit has shown are still the Python's: power, brightness, and the solid red frame. The T3.7 hardware check is still the user's.

It takes the Python panel's flags (`host/tallowd/src/panel/setup.rs` lists them), plus `--mesh auto|off` and `--mesh-port <path>` for the mesh host it runs on the root board. That child does not pass `--bluez`; this session keeps the host seed ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#this-host)). A preview refuses both. The real panel reads `secrets/panel/password`, as the Python did. Its log prints `Connected ...` on a link, or `Connect failed (...)` and then `Reconnect failed (...)` while the box is out of reach.

### Rust codec (`tallow-govee`)

`host/tallow-govee` is the H7020 codec in Rust. Its default build has no Bluetooth code. The `ble` feature adds the transport contract that `tallowd` uses for its BlueZ link. `tests/vectors.rs` checks all 412 vectors in `host/tallow-govee/tests/vectors.json` against the codec, refusals included, and it fails on any unknown kind. `archive/tools/dump_h7020_vectors.py` wrote that file and `host/tallow-govee/scenes.json`; it is archived, so both are now fixed data and nothing in `check` regenerates or compares them. Two runs write identical bytes of both. The crate has 5 unit tests and 2 vector tests. No new crate.

The five query frames are firmware `aa06`, hardware `aa07`, configured strings `aa0f`, power `aa01`, and brightness `aa04`. Pact 2/1 builds the same five as pact 1/1. The Rust query builders in `src/frame.rs` take no pact argument, and the vector check builds each query from its name alone.

Colour-mode status (`0x05`) is decoded in `src/status.rs`: static kelvin, a scene id, a diy code, and music mode. A domain the schema does not name, `0x99`, is integer 153, and the vector fields are `{"domain": "153"}`.

Scene lookup in `src/scene.rs` maps `ß` and `ẞ` to `ss` before lowercasing, so `Cherry bloßoms` finds Cherry blossoms (catalogue code 2092).

### Agent page

The menu tile Agent (`app/menu_page.html`) goes to `/agent`. The page is `app/agent_page.html`: the terminal under a one-line top bar (back to `/`, `agent` and `logs` view buttons, a theme picker, and an `eye` toggle). It does not load `panel.css` (the palette is copied in) and has no heading. Phone keyboard handling is in that file.

- **Rendering:** xterm 6 with `@xterm/addon-webgl` (it falls back to the DOM renderer without WebGL) and JetBrains Mono, all served from `app/vendor/` ([`VERSIONS.tsv`](../../app/vendor/VERSIONS.tsv)).
- **Themes:** `tallow` (the panel palette), `solarized dark` and `midnight`. The choice is kept in the browser's `localStorage`.
- **Ctrl+C:** restarts the session (a new socket, so a new `hermes --tui --continue`) when it has ended or printed nothing for 3 s. Otherwise it goes to the app as usual. An ended session prints `[session ended: ctrl+c to restart]`.
- **Logs view:** `logs` opens a second, read-only terminal on `/agent/logs`: `podman logs -f` of `agent-den-hermes` plus `tail -F /opt/data/logs/*.log` inside it (container, agent, gateway, errors, sessions), 20,000 lines of scrollback. That socket has its own session slot, so it never hangs up the agent. A dropped stream reconnects forever (1 s, doubling to 10 s), and again when the tab becomes visible.
- **Selection and clipboard:** the page swallows the app's mouse-reporting modes (DECSET 9, 1000–1006, 1015, 1016), so a drag selects text. Ctrl+Shift+C copies the selection; Ctrl+Shift+V pastes. Plain Ctrl+C stays a terminal key.
- **Eye pane:** the toggle opens a right-hand pane showing the fpga-eye crop (`http://192.168.86.3:18765/latest.jpg`, polled every 500 ms only while open). White-on-black text over the image: `cam` fps (the camera) and `view` fps (how often this page gets a crop) in the upper right; in the lower left, the live decode from `fpga/worker/live_rx.py` (`fpga-live-rx.service`): state, error rate over the last 20 copies, first-pass rate, and the newest copy's word count, CRC, start time and words. A collapsed `diag` section (its open state is kept per browser) has the rest, from `http://192.168.86.3:18765/stats.json` once a second: uptime, camera, calibration state and runs, the live decoder (pilot, contrast, decode time, a `#`/`+`/`x` strip per copy, the last four copies), and the worker's `board-report` decodes (`hermes/eye/decode.jsonl`). Times are workstation uptime seconds (`CLOCK_BOOTTIME`). `hermes/eye/eye.py` serves `stats.json` with `Access-Control-Allow-Origin: *`. Below 700 px wide, the pane replaces the terminal.
- **Type and scroll modes:** a click or tap on the terminal (not a drag, which selects) switches modes, and so does the `type`/`scroll` button. Type: the prompt has the keyboard, and the wheel is ignored (xterm would turn it into Up/Down, which walks the prompt history). Scroll: the prompt is released; the wheel or a one-finger drag sends SGR wheel reports to hermes (Shift+Up/Down if it never asked for SGR mouse mode), PgUp/PgDn and Up/Down scroll, and a printable key or Enter goes back to type mode carrying that key. Bar buttons keep the current mode. Ctrl+Alt+= and Ctrl+Alt+- change the font size (kept per browser; a phone starts at 13 px).
- **Stats under the eye:** a third read-only terminal on `/agent/stats` runs `tools/agent_stats.py` on the panel host, which is also the hypervisor of the den VM (`bazzite-console`). One persistent ssh carries a sampler on its stdin (nothing is installed in the VM) that prints one JSON line a second; the same sampler code runs in-process for the host. VM side: GPU (edge, junction and memory temps with their critical limits, busy %, core clock, VRAM MB bar, memory clock, watts/cap), then a `ctx` bar. That bar is a live Hermes session's last priced prompt plus its completion, over the smaller of the loaded model window (`http://127.0.0.1:1234/api/v0/models`) and `context_length` in the den config. One session has no label. Several sessions (at most eight) are labeled, a child as `sub`. None shows `ctx —`. Then per-vCPU bars in two columns with max core and clock, and a memory bar and MB free. Host side: a per-thread strip with average, max and load, package, core and NVMe temps, memory bar (DDR4 RDIMM; the speed needs root), disk and network rates, and each VM's qemu CPU and RSS. Agent processes: everything in the den container's cgroup (`agent-den-hermes.service`) in the VM plus everything in the worker's cgroup (`fpga-lab-worker-watch.service`) here, sorted by CPU, each with a short name and a `doing` column built from its argv (a `python -c` stub shows the end of its code, where the module name is). The `hw` button in the bar hides or shows that terminal (kept per browser as `agent.hw`). Hiding closes its socket, which frees one of the 4 viewer slots and ends that tab's sampler ssh; showing it reconnects. When `~/.config/tallow/annex/` holds `target`, `id_ed25519`, and `known_hosts`, the script also streams hermes-1's sample, drawn as an `ANNEX` block (services, loaded models, their context) and `ann` rows in the process table ([hermes-1 monitor](hermes-1-rtl-sdr.md#monitor-display)). A dropped ssh is retried every 3 s; the socket reconnects forever. Each viewer's socket runs its own copy of the script (2026-11-14): up to 4 at once, and a fifth gets `too many stats viewers (4 at most)…` and a close; no viewer hangs up another (before, one session was shared and two open tabs killed each other about once a second, so the pane stayed on `waiting for the first sample…`). The page's retry (1 s, doubling to 10 s) resets only after a socket has stayed open 10 s. When the den is not live, the DEN line shows ssh's last stderr line, for example `den reconnecting: ssh: connect to host … timed out`, cut to the pane width. `tools/tests/test_agent_stats.py` checks that stderr line. `tools/mesh.sh check` does not run it ([docs/01](../01-bluetooth-server-hardware-and-proxies.md#multi-hop-mesh)).

`GET /agent/pty`, `GET /agent/logs`, and `GET /agent/stats` are house-LAN WebSockets. Each needs the browser cookie. Without one it is 401 `{"detail":"login"}`. The agent socket answers 404 `{"detail":"not found"}` for `GET /agent`, those three sockets, and the six `/vendor/` files below. The broker allowlist was not extended, so the guest does not get this page. Nothing on the den changed: no new `-T` port, volume, or publish.

The session runs one fixed command. Nothing in the request is placed on that command line.

```text
ssh -o BatchMode=yes -o ConnectTimeout=8 -o StrictHostKeyChecking=yes \
  -o ClearAllForwardings=yes -o ForwardAgent=no -o ForwardX11=no \
  -tt cbronson@192.168.86.41 \
  podman exec --user 10000 --interactive --tty agent-den-hermes \
  /opt/hermes/bin/hermes --tui --continue
```

`-tt` is before the host, so ssh allocates a remote pty and window changes reach `podman exec --tty` and `hermes --tui`. A new socket hangs up the previous one. The process is given only `HOME`, `USER`, `LOGNAME`, `PATH`, `TERM` (`xterm-256color`), and `LANG` (`C.UTF-8`). The code is `host/tallowd/src/panel/agent_tui.rs`.

xterm 6 is vendored in `app/vendor/`. `xterm.mjs` and `xterm.css` are `@xterm/xterm` 6.0.0. `xterm-addon-fit.mjs` is `@xterm/addon-fit` 0.11.0. `xterm-addon-webgl.mjs` is `@xterm/addon-webgl` 0.19.0. `jetbrains-mono-400.woff2` and `jetbrains-mono-700.woff2` are `@fontsource/jetbrains-mono` 5.3.0. The hashes are in `app/vendor/VERSIONS.tsv`. The page serves them at `/vendor/xterm.mjs`, `/vendor/xterm.css`, `/vendor/xterm-addon-fit.mjs`, `/vendor/xterm-addon-webgl.mjs`, `/vendor/jetbrains-mono-400.woff2`, and `/vendor/jetbrains-mono-700.woff2`, each behind the cookie. The fonts are `font/woff2`. The page sizes the grid from a detached font probe and the `#screen` client box. xterm 6 scales `.xterm-rows` with the column count, so a cell taken from those rows cannot grow the grid. `scrollback` stays 0. The page fits after `document.fonts.ready`, then opens `/agent/pty`, and refits from a `ResizeObserver`. The xterm viewport scrollbar is hidden.

`tools/tests/panel_contract.py` checks `/agent`. On 2026-11-07 `tools/mesh.sh check --fast` passed the host tests (tallowd 348) and then stopped on a firmware format check in the cam crate. The live panel is still `host/target/live/tallowd`. `tools/deploy_panel.sh` has not been run for this page, and that process was not restarted. No board was flashed.

### Agent socket

The socket is `data/panel/agent.sock`, mode `0600`. It sees the H7020 API, four compact traffic summaries (`GET /api/traffic/live`, `GET /api/traffic/hour`, `GET /api/traffic/day`, and `GET /api/traffic/week`), and `POST /api/traffic/alias`, which returns the addresses for one summary label. The 404 list is in [routes](keyestudio-mb0200-s3-cam.md#routes), and the body is `{"detail":"not found"}`. `POST /login` with a password field is that same 404. `GET /` on the socket is 200 and the login form. `GET /api/state` is 401 `{"detail":"login"}`, including when the browser cookie is sent. The house-LAN port accepts the browser cookie and rejects `Authorization`. The socket accepts the bearer and rejects the cookie. `tools/panel_broker.py` (now `archive/tools/panel_broker.py`; the Rust `host/tallow-broker` replaces it) is the process that calls it. The broker listens on vsock port `17620` and accepts only the `bazzite-console` guest CID in `secrets/panel/broker.json`. It adds the bearer from `secrets/panel/hermes.token` (mode `0600`) and forwards the read and control routes, plus those four traffic GETs and `POST /api/traffic/alias`. `/agent` is not on that allowlist ([Agent page](#agent-page)). A query string is still 400. A client `Authorization`, `Cookie`, library or schedule write, `POST /api/traffic/clear`, or `POST /api/traffic/layout` is refused before the socket. `GET /api/traffic/alias` is refused the same way.

The guest does not receive the socket file, the token, the house-LAN panel, or `10.87.0.0/24`. On the guest, `tallow-proxy` listens on `127.0.0.1:17620` and dials vsock CID 2. The Hermes container's pasta line forwards that loopback port (`-T 17620`). The container still has no route and no DNS. The user unit is `tools/tallow-panel-broker-rust.service`, installed as `~/.config/systemd/user/tallow-panel-broker-rust.service` and enabled. `tools/deploy_panel.sh` installs the repo file, whose `ExecStart` is the live binary ([Rust panel](#rust-panel-tallowd-panel)). The Python unit is `archive/tools/tallow-panel-broker.service` and is disabled. The panel and the broker have to be the same user. A root panel leaves `agent.sock` mode `0600` owned by root, and the broker cannot open it.

The token command below is the archived `archive/tools/panel_token.py`; no Rust replacement exists yet.

```bash
.venv/bin/python archive/tools/panel_token.py create hermes
.venv/bin/python archive/tools/panel_token.py create hermes --scopes read,control
.venv/bin/python archive/tools/panel_token.py create hermes --scopes read,control --secret-file secrets/panel/hermes.token
```

Without `--secret-file`, the command prints a bearer once. With it, the secret is written to that path at mode `0600` and stdout stays empty. Either way the sha256 is stored in `secrets/panel/agents.json` (mode `0600`). The same name replaces the stored hash. Scopes are `read` (state and lists), `control` (power, brightness, color, scene, paint, and apply), `library` (save and delete patterns), and `schedule` (save and delete schedules). `traffic` is the compact sighting summaries and the lookup from one label to its addresses. It is not one of those four, so the browser cookie does not have it and `GET /api/manifest` does not list it or the traffic routes. A token record may name `traffic` beside the others. The Hermes token is `read` and `control` until that record gains `traffic`. There is no scope that mints tokens or sends raw frames. `GET /api/manifest` on the socket is the tool schema: scene names, pattern and schedule fields, bulb count, and the absences (DIY, music, Kelvin, raw frames). On the house LAN it is 404 `{"detail":"not found"}`. On the socket without a bearer it is 401 `{"detail":"login"}`. Agent calls are appended to `data/panel/audit.jsonl` with the token name, not the secret.

State and the manifest include `"device": "h7020"`.

The Rust broker is `host/tallow-broker`, and the user unit above is the one running. The Python broker and its unit are archived. Its 29 tests in `host/tallow-broker/tests/panel_broker.rs` cover the same rules, the four traffic GETs, and `POST /api/traffic/alias`. Its deviations from the Python are all tighter, and they are listed in [T3.8](../plans/rust-conversion/p3-panel.md#t38-agent-broker). The traffic paths are one more deviation: the Python allowlist does not have them.

## Wi-Fi

This box still phones home if it remembers the house Wi-Fi. Forget that SSID and leave it off `tallow-iot`. BLE works with no Wi-Fi. GATT commands stay on the local link; the pinned codec does not clear a saved network. Provisioning asks the control box to reach Govee, and the sandbox offers no default route. There is no LAN Control toggle to enable on this SKU.
