# F: The printer in the tallow panel

Read-only status on a `/printer` page, with the printer cam beside it. The panel reaches Moonraker on the LAN with GETs from a fixed list (decision S7). It sends no G-code and no POST, and it does not proxy Mainsail.

None of this needs the printer. Tests use a fake Moonraker.

## F1 Read-only Moonraker client in `tallowd`

- **Tier:** **Sonnet 5.5.** New code that parses bytes from the network, with a cache shared across tasks. **Pi:** none.
- **Needs:** A2.
- **Files:** new `host/tallowd/src/printer.rs`, `host/tallowd/src/main.rs` (module and flags), `host/tallowd/src/panel/mod.rs` (state), tests in `printer.rs`.
- **No new dependency.** `tallowd` has no HTTP client. Write a minimal HTTP/1.1 GET over `tokio::net::TcpStream`, as `cams.rs` dials its cams: `Connection: close`, `CONNECT_TIMEOUT` 3 s, a whole-request deadline of 5 s, a body cap of 64 KiB, `Content-Length` or read-to-close, and no chunked decoding (send `HTTP/1.0`-style headers if Moonraker would otherwise chunk, and test it). Anything else is a `Stale` result, never a panic.
- **Do:**
  - Panel flag `--printer <ipv4>[:port]` (default port 7125). Absent means the feature is off. Refuse at start-up an address in `10.87.0.0/24`, or anything but an IPv4 literal.
  - The paths are `const`s, and the only ones the module can send:
    - `/server/info`
    - `/printer/objects/query?webhooks&print_stats&display_status&virtual_sdcard=progress&extruder=temperature,target&heater_bed=temperature,target&toolhead=homed_axes`
  - The request builder takes an enum of those two, not a string. The method is always `GET`.
  - One background task polls every 5 s while the panel runs and keeps the last `Snapshot` behind a lock: `klippy_state`, `state_message`, `print_state`, `filename`, `progress` (0..1), `print_duration_s`, extruder and bed `temperature` and `target`, `homed_axes`, `fetched_at`, and `stale: bool` with a reason. A page load reads the cache, never dials.
  - The parser takes `serde_json::Value` and pulls each field with checks. A missing or wrong-typed field is `None`, and does not fail the whole snapshot. Clamp `progress` to 0..1. Cap `filename` at 255 chars and `state_message` at 512.
- **Tests (named as sentences):** a fake server on `127.0.0.1` answers each case: a good reply; a reply over 64 KiB is stale; a reply that never finishes is stale within the deadline; a non-200 is stale; garbage JSON is stale; a reply missing `heater_bed` keeps the other fields; the fake server records that every request was a `GET` to one of the two paths; `--printer 10.87.0.30` is refused.
- **Done when:** `tools/mesh.sh check --fast` passes with the new tests named in its output.
- **Stop if:** the panel state struct would need a change in `access.rs` or the agent socket. The agent socket gets no printer route in this plan.

## F2 `/printer` page and route

- **Tier:** Grok 4.7 `high`. **Pi:** none.
- **Needs:** F1.
- **Files:** `host/tallowd/src/panel/routes.rs`, `host/tallowd/src/panel/pages.rs`, `host/tallowd/src/panel/tests.rs`, new `app/printer_page.html`, `app/menu_page.html`, `app/panel.css`, new `tools/tests/printer_page_harness.js`, new `tools/tests/test_printer_page.py`, `tools/mesh.sh` (run the new test in `check --fast`), `tools/deploy_panel.sh` (pass `--printer` from `printer/ender3/host.env` `PRINTER_ADDR` when it is set).
- **Do:** follow `/devices` exactly: same login check, same `get_only`, same page serving.
  - `GET /printer`: the page. `GET /api/printer`: the cached `Snapshot` as JSON, plus `mainsail_url` (`http://<addr>/`). Both 404 when `--printer` is absent. The menu tile **Printer** shows only when it is set.
  - The page polls `/api/printer` every 5 s, and shows state, file, progress bar, elapsed time, nozzle and bed temperature over target, and "stale since …" when stale. Every string goes through `textContent`. No `innerHTML`.
  - A link "Open Mainsail" with the note "opens only from rustlan". The slicer runs on rustlan ([MEASURED.md](../../../printer/ender3/MEASURED.md)).
  - No buttons that act on the printer.
- **Tests:** Rust route tests in `panel/tests.rs`: 404 when off; 302 to login without a cookie; 200 with one; `POST /api/printer` is 405. The JS harness: a hostile `filename` (`<img src=x onerror=…>`) renders as text; stale shows the reason; `progress` 1.5 renders as 100 %.
- **Done when:** `tools/mesh.sh check --fast` passes. The daemon build and contract run follow the tree-review run rule on `host/target/release` (finding 15): skip them and say so when the live panel runs from that path.

## F3 Printer cam on `/printer`

**Changed 2026-11-19:** a cam with `place` `printer` already has its own `/printer` page (the plain viewer; see the [cam note](../../devices/keyestudio-mb0200-s3-cam.md#printer-cam)). F2 therefore adds the status to that existing route, and F3's `--printer-cam` flag is not needed: show the cams whose `place` is `printer`. The route is not 404 when `--printer` is absent, because the cam works without Moonraker; only the status block is.

- **Tier:** Grok 4.7 `med`. **Pi:** none.
- **Needs:** F2, the user's [U7](user-actions.md#u7-mount-the-printer-cam) (the cam id).
- **Files:** `host/tallowd/src/main.rs` (flag), `host/tallowd/src/panel/routes.rs`, `app/printer_page.html`, `tools/deploy_panel.sh`, `printer/ender3/host.env` (`PRINTER_CAM=`), tests.
- **Do:** panel flag `--printer-cam <cam id>`. `/api/printer` adds `cam: "<id>"` only when that id is in the live cams inventory, and `null` otherwise. The page shows `<img src="/cams/<id>/stream">` beside the status. That is the same origin, so the cookie goes with it, and the shared hub in `cams.rs` keeps it to one upstream connection. The cam is not added to `cams.json` by this task: the user's Settings row does that.
- Do not add a field to `cams.json`. `sync_panel_cams.py` merges rows, and a new field there is one more thing it can drop.
- **Tests:** an id not in the inventory gives `cam: null`; one that is gives the id; the harness renders no `<img>` for `null`.
- **Done when:** `tools/mesh.sh check --fast` passes.

## F4 Contract and docs pass

- **Tier:** Grok 4.7 `med`. **Pi:** none.
- **Needs:** F3.
- **Files:** `tools/tests/panel_contract.py`, `docs/devices/creality-ender3-v422.md` (`## Panel`), `AGENTS.md` (the LAN panel row and the "Finish the web app" paragraph: add `/printer`), `docs/05-target-webapp-architecture.md` (one line under the API surface: `GET /api/printer`, read-only).
- **Do:** the contract starts a stdlib fake Moonraker on `127.0.0.1`, starts its preview with `--printer 127.0.0.1:<port>`, and checks `/printer` and `/api/printer` as in F2. At the end, the fake reports that every request it received was a `GET` to one of the two allowed paths. A preview without `--printer` gives 404 on both.
- **Done when:** `.venv/bin/python tools/tests/panel_contract.py` passes after `tools/mesh.sh daemon build`, under the same `host/target/release` rule as F2. If the run rule says skip, write the skip in the report and leave the task **Code done, contract not run**.
