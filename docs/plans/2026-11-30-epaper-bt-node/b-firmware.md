# B: Firmware

The desk unit's firmware is two crates. Everything that can be tested on this host is in the first.

| Crate | Path | What |
| --- | --- | --- |
| `tallow-desk-core` | `firmware/desk-core` | `std`, no ESP dependency. Status parser, token check, HTTP framing, screen layout, refresh policy, button debounce, BUSY wait. Tested on the host with `cargo test` |
| `tallow-desk` | `firmware/desk` | ESP-IDF binary for the XIAO ESP32-S3. Display driver, Wi-Fi station, HTTP listener, main loop. Built in the cam's pinned image. Nothing in it is testable without a board, so it stays thin |

## Libraries

| Need | Choice | Notes |
| --- | --- | --- |
| Wi-Fi, NVS, logging | `esp-idf-svc` 0.53, same features as `firmware/cam/Cargo.toml` | |
| SPI and GPIO | `esp-idf-svc::hal` (re-exports `esp-idf-hal`) | |
| Drawing | `embedded-graphics` with the built-in `mono_font::ascii::{FONT_6X10, FONT_10X20}` | No font crate |
| Panel driver | `epd-waveshare` (module chosen by [U1](user-actions.md#u1-read-the-display-controller)), else a hand-written driver | [B5](#b5-display-driver) |
| JSON | `serde` + `serde_json` | In `desk-core` only |
| Bluetooth, ESP-NOW, mesh key | **None** | D6. `CONFIG_BT_ENABLED=n` |

## State machine

```text
 boot ──▶ show "tallow desk / joining" (full refresh) ──▶ join tallow-iot
                                                              │
        ┌─────────────────────────────────────────────────────▼───────┐
        │ idle: every 500 ms take the newest POSTed status, if any    │
        │   policy.on_status(new)      policy.on_tick(now)            │
        │   Draw?  ──▶ render ──▶ wake panel ──▶ refresh ──▶ deep sleep│
        └──────────────────────────────────────────────────────────────┘
```

## Refresh rules

The constants below are starting values in one `Limits` struct. They are not measured. [P5](d-build.md#p5-harden) records the measured refresh times and the vendor's stated limits.

| Constant | Start | Meaning |
| --- | --- | --- |
| `min_full_interval_ms` | 180,000 | Do not full-refresh more often. Waveshare-family panels advise about 3 minutes. `unverified` for LAFVIN |
| `max_partials` | 10 | Partial refreshes before the next full is wanted |
| `min_progress_interval_ms` | 30,000 | Progress bar and time text redraw at most this often |
| `min_draw_gap_ms` | 2,000 | Coalesce a burst of changes into one draw |
| `stale_after_ms` | 60,000 | No valid POST for this long marks the host stale |
| `max_full_age_ms` | 86,400,000 | The next draw after this long since the last Full is a Full, however few partials there were. The Waveshare family advises a refresh at least once a day. `unverified` for LAFVIN |

After every refresh the panel goes into deep sleep. A panel left powered with an image can fade and is not meant to sit that way. Waking needs a hardware reset and a re-init.

## Config

No runtime config in v1. The SSID (must be `tallow-iot`), the Wi-Fi password, and the bearer token are baked at build from gitignored `firmware/desk/secrets.yaml`: `wifi_ssid`, `wifi_password`, `desk_token`. A build with a missing or empty key, a wrong SSID, or a token that is not 32 hex characters fails and prints the file and key names, never a value. Changing any of them is a rebuild.

---

## B1 Scaffold the crates and the build commands

- **Tier:** Grok 4.7 `high`.
- **Read:** `firmware/cam/Cargo.toml`, `firmware/cam/build.rs`, `firmware/cam/sdkconfig.defaults`, `firmware/cam/partitions.csv`, and in `tools/mesh.sh` only these, found with `grep -n`: the `CAM_*` variables near line 114, `idf_s3`, `idf_flash`, `cam_logged`, `hide_cam_target`, the `cam-build` and `cam-size` cases, and `run_check`. Also `tools/cam_build_scan.py` (the head, to see how it takes a log and a secrets path).
- **Files:** new `firmware/desk-core/` (`Cargo.toml`, `src/lib.rs`, empty module files `status.rs`, `request.rs`, `layout.rs`, `policy.rs`, `buttons.rs`, `util.rs`), new `firmware/desk/` (`Cargo.toml`, `build.rs`, `sdkconfig.defaults`, `partitions.csv`, `src/main.rs`), `tools/mesh.sh`, `.gitignore`, `docs/devices/epaper-bt-node.md` (`## Build`).
- **Do:**
  - `desk-core`: a library with the dependencies named above, one trivial passing test, and `#![forbid(unsafe_code)]`.
  - `desk`: copy the cam's `Cargo.toml` shape, with `tallow-desk-core = { path = "../desk-core" }` and no `tallow-mesh-core`, no `tallow-cam-hal`, no camera component. `main.rs` prints `tallow-desk` and the free heap, then loops on `FreeRtos::delay_ms(1000)`. Add `#![warn(clippy::undocumented_unsafe_blocks)]`.
  - `build.rs`: adapt the cam's. It reads `/run/secrets.yaml` (or `WIFI_SECRETS_FILE`), requires `wifi_ssid == "tallow-iot"`, a non-empty `wifi_password` of at most 64 bytes, and `desk_token` of exactly 32 hex characters. It writes the three into `OUT_DIR` with mode `0600`. It reads no mesh key and no `ota.pub`.
  - `sdkconfig.defaults`: 8 MB flash (`CONFIG_ESPTOOLPY_FLASHSIZE_8MB=y`), DIO at 80 MHz, `CONFIG_BT_ENABLED=n`, `CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG=y`, `CONFIG_FREERTOS_HZ=1000`, 240 MHz, the custom partition table. No PSRAM. No `CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE` until B9.
  - `partitions.csv`: `otadata` at `0x9000` (`0x2000`), `phy_init` at `0xB000` (`0x1000`), `app0` at `0x10000` and `app1` at `0x310000` (each `0x300000`), `nvs` at `0x610000` (`0x70000`). Everything ends below `0x800000`.
  - `tools/mesh.sh`: add `desk-check` (in the rust-host image: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` in `firmware/desk-core`), `desk-build` (like `cam-build`, mounting `firmware/desk`, `firmware/desk-core`, and the real `secrets.yaml` read-only; it fails early if that file is missing; the log goes through `cam_build_scan.py` with the desk secrets path), `desk-size` (image against the `0x300000` slot), and `desk-flash <port> <elf> <bootloader> <partitions>` (like `idf_flash` with `--flash-size 8mb`; **write it, do not run it**). Add the usage lines to the header. `check --fast` runs `desk-check`. Without `--fast`, `check` also runs desk clippy and a desk build **using a throwaway secrets file** that `check` writes into a `mktemp` directory (SSID `tallow-iot`, a dummy password, a dummy token), so it needs none of the user's secrets.
  - `.gitignore`: `firmware/desk/target/` and `firmware/desk-core/target/`. `secrets.yaml` is already ignored by pattern. Run `git check-ignore -v firmware/desk/secrets.yaml` and show the output.
  - Device note: a `## Build` section with the commands.
- **Done when:** `tools/mesh.sh desk-check` passes. `tools/mesh.sh check` passes, with the desk build using the throwaway file. A throwaway file with SSID `house-wifi`, with a 31-character token, and with a missing `desk_token` each make the build fail with a message that names the key and does not contain the value (try the three, then revert). `git status` shows no secret file and no `target/` tree.
- **Stop if:** the rust-host image cannot fetch `serde` or `embedded-graphics` (report the error), or `idf_s3` would have to change for the cam to keep building. Add a `desk` variant instead.

**Done (2026-11-30).** `tools/mesh.sh desk-check` passed (1 test). `tools/mesh.sh check` passed, and its desk clippy and firmware build used the throwaway secrets file. A secrets file with SSID `house-wifi` failed saying `wifi_ssid must be tallow-iot`. A 31-character token failed saying `desk_token must be 32 hex characters`. A file with no `desk_token` failed saying `desk_token is missing or empty`. None of those messages contained the bad value. `git check-ignore -v firmware/desk/secrets.yaml` prints `.gitignore:55:secrets.yaml`. No secret file and no `target/` tree are in `git status`.

## B2 Status parser and token check

- **Tier:** Grok 4.7 `med`.
- **Needs:** B1.
- **Read:** [contract.md](contract.md) (all of it), `firmware/desk-core/src/lib.rs`.
- **Files:** `firmware/desk-core/src/status.rs`, `firmware/desk-core/src/lib.rs`.
- **Do:**
  - `pub enum Link { Connected, Disconnected, Pairing, Unknown }`, `pub enum Playback { Playing, Paused, Stopped, Unknown }`, and `pub struct Status` with the contract's fields. Strings are `String`, positions are `Option<u32>`, volume is `Option<u8>`.
  - `pub fn parse(body: &[u8]) -> Result<Status, ParseError>`, with `ParseError::{TooLarge, BadJson, BadVersion}`. A body over 1024 bytes is `TooLarge` before any parse. Follow the contract's table for every field: an unknown `link` or `playback` string is `Unknown`, an out-of-range number is `None`, a string is cut to 96 bytes on a character boundary and then every byte outside `0x20`–`0x7E` becomes `?`, unknown fields are ignored, and a wrong type for a known field is `BadJson`.
  - `pub fn token_ok(given: &[u8], want: &[u8]) -> bool`: compares every byte of equal-length inputs with no early exit, and returns false for different lengths. No `==` on the slices.
  - No `unwrap`, `expect`, or indexing on input outside tests.
- **Done when:** `tools/mesh.sh desk-check` passes. Tests named as sentences cover: the example body in the contract; a body of exactly 1024 bytes parses and 1025 is `TooLarge`; `v` of 2, `"1"`, and missing are `BadVersion` or `BadJson` as the contract says; a 300-byte title is cut to 96; a title with emoji, a NUL, and a newline becomes `?` for each byte; a negative position and `86400` are `None`; a float position is `BadJson`; deeply nested arrays do not panic; `token_ok` is true for equal, false for one flipped byte at each of the 32 positions, false for a shorter or longer value, and false for empty against non-empty.
- **Stop if:** `serde_json` needs a feature this plan does not name.

## B3 Screen layout and golden frames

- **Tier:** Grok 4.7 `high`.
- **Needs:** B2.
- **Read:** `firmware/desk-core/src/status.rs`, and the `embedded-graphics` `MonoTextStyle`, `Text`, `Rectangle`, and `DrawTarget` docs in the unpacked crate under `firmware/mesh/.cache/registry/src/` (only after B1's build has fetched it).
- **Files:** `firmware/desk-core/src/layout.rs`, `firmware/desk-core/tests/layout.rs`, `firmware/desk-core/tests/golden/*.pbm`.
- **Do:** A `Frame` is 5,000 bytes, 25 bytes a row, 200 rows, most significant bit first, in the controller's convention: **1 is white, 0 is black**. `pub struct View { status: Status, stale: bool, position_now: Option<u32> }` and `pub fn render(view: &View) -> Frame` draw this layout. All text is black on white. All coordinates are pixels from the top left, and the text origin is the top of the glyph box. Text keeps a 5-pixel margin on both sides (x=5 to x=195), because a bare panel's active area sits under a bezel and a glyph at x=0 can be clipped. That makes the wrap width 19 columns at 10 pixels and 31 at 6 pixels.

  | Region | y | Font | Content |
  | --- | --- | --- | --- |
  | Status bar | 4 | 6x10 | Left: `BT OK`, `BT --`, `PAIRING`, or `BT ?` for `connected`, `disconnected`, `pairing`, `unknown`. Centre: `PLAY`, `PAUSE`, `STOP`, or blank for unknown. Right, right-aligned to x=195: `NO HOST` when `stale`, else `V<pct>` when volume is known, else blank |
  | Rule | 18 | | One pixel, full width |
  | Title | 24, 46, 68 | 10x20 | Word-wrapped to 19 columns, at most 3 lines. A word over 19 characters is broken. If text remains after line 3, line 3 ends in `...`. Empty title and playback not `playing` shows `Nothing playing` |
  | Artist | 96 | 10x20 | One line, 19 columns, `...` on overflow |
  | Album | 122 | 6x10 | One line, 31 columns, `...` on overflow |
  | Progress bar | 166 to 173 | | Outline x=8 to 191, 1 pixel. Fill inside the outline from x=9, width = `round(182 * position / duration)` in integer maths, clamped to 182. Drawn only when both are known and the duration is above 0 |
  | Times | 180 | 6x10 | Left `m:ss` of the position at x=8. Right `m:ss` of the duration, right-aligned to x=191. A time of an hour or more shows `h:mm:ss` |

  `position_now` replaces `status.position_s` when it is `Some`. Nothing is drawn below y=190. Write the goldens as PBM (`P1`, 200 by 200) for these scenarios: playing with a long title and artist; paused with short strings; stopped with nothing; disconnected and stale; a 96-byte title and artist and album; a duration of an hour or more. The test regenerates a golden only when `UPDATE_GOLDEN=1` is set, and a failing comparison prints the first differing row.
- **Done when:** `tools/mesh.sh desk-check` passes. Tests named as sentences cover: the frame is 5,000 bytes; two renders of one view are byte-equal; every pixel outside the table's regions is white; the fill width at 0, half, and full is 0, 91, and 182; a position past the duration clamps; a missing duration draws no bar; a title of 19 `W` characters fits on one line and a 20th breaks; no pixel is black in columns 0 to 3 or 196 to 199; each golden matches. State in your report that the goldens were produced by the code under test, and that the user checks one by eye ([U8](user-actions.md#u8-look-at-a-golden-frame)).
- **Stop if:** a region needs a font other than the two named, or text does not fit its row.

## B4 Refresh policy

- **Tier:** Grok 4.7 `high`.
- **Needs:** B2.
- **Read:** `firmware/desk-core/src/status.rs`, this file's "Refresh rules", [contract.md](contract.md#heartbeat-and-staleness).
- **Files:** `firmware/desk-core/src/policy.rs`, `firmware/desk-core/tests/policy.rs`.
- **Do:** A pure state machine, no clock of its own. `Limits` holds the constants above with `Default`. `Policy::new(limits)`, `on_status(&mut self, now_ms: u32, s: Status)`, and `on_tick(&mut self, now_ms: u32) -> Option<Draw>`, where `Draw { kind: Kind::{Full, Partial}, view: View }`. The rules:
  1. The first draw after boot is Full, and it is the boot screen when no status has arrived.
  2. A change in `link`, `playback`, `title`, `artist`, or `album` wants a draw.
  3. A change in position or duration alone wants a draw only while `playing`, and only when `min_progress_interval_ms` has passed since the last draw. A jump of more than 5 seconds from the expected position counts as a change of kind 2.
  4. A wanted draw closer than `min_draw_gap_ms` to the last one waits. It is not dropped.
  5. The kind is Full when `partials_since_full >= max_partials` and `min_full_interval_ms` has passed since the last Full. Otherwise Partial. A Partial never waits for the interval.
  6. No valid status for `stale_after_ms` draws once with `stale = true`. The first valid status after that wants a draw, **even when it is identical to the last one**, because the screen shows `NO HOST` and nothing else has changed. That draw clears `stale`.
  7. An identical status draws nothing, however many arrive, except the one that clears `stale` (rule 6).
  8. All clock maths uses `wrapping_sub` on `u32`.
  9. A draw wanted by rule 2, 3, or 6 is a Full when `max_full_age_ms` has passed since the last Full. If nothing is wanted for that long, one Full of the current view is drawn anyway, so a panel that shows one track for a day is still refreshed.
- **Done when:** `tools/mesh.sh desk-check` passes. Sentence-named tests with a fake clock cover each rule, and also: the eleventh change after a full is Partial until 180 s have passed and Full after; two track changes 500 ms apart give one draw, with the second one's content; 1,000 identical statuses over 10 minutes give no draw after the first; playing for 5 minutes with only position creep gives 10 draws or fewer; a stale draw followed by one identical status draws again, and a second identical status draws nothing; a view that never changes draws one Full 24 hours after the last one; `now_ms` crossing `u32::MAX` behaves the same as the middle of the range for each of rules 3, 4, 5, 6, and 9.
- **Stop if:** a rule here contradicts [contract.md](contract.md). Report which.

## B5 Display driver

- **Tier:** Grok 4.7 `high`.
- **Needs:** B1, B3, and [U1](user-actions.md#u1-read-the-display-controller). If `docs/devices/epaper-bt-node.md` does not record the controller, stop.
- **Read:** `firmware/desk-core/src/layout.rs` (the `Frame` type only), `firmware/desk-core/src/util.rs`, the unpacked `epd-waveshare` source under `firmware/mesh/.cache/registry/src/` (the module for the controller U1 names), and any controller datasheet in `references/vendor/`.
- **Files:** `firmware/desk/src/display.rs`, `firmware/desk/src/bringup.rs`, `firmware/desk/src/main.rs`, `firmware/desk/Cargo.toml`, `firmware/desk-core/src/util.rs`, `docs/devices/epaper-bt-node.md`.
- **Do:**
  - `util.rs` in `desk-core`: `wait_until(poll: impl FnMut() -> bool, delay: impl FnMut(u32), now: impl FnMut() -> u32, timeout_ms: u32) -> Result<(), Timeout>`, polling every 10 ms through `delay`. Test it with fakes: it returns at once when ready, returns `Timeout` after the timeout on a never-ready fake, and survives the clock wrapping.
  - `display.rs`: a `Display` that owns the SPI device and the CS, DC, RST, and BUSY pins from [a-hardware.md](a-hardware.md#wiring). Methods: `draw_full(&Frame)`, `draw_partial(&Frame)`, and `sleep()`. Each draw starts with a hardware reset and a full init, because the panel was in deep sleep, then writes the frame, refreshes, waits for BUSY through `wait_until` with a 5-second timeout, and sleeps the panel. A BUSY timeout returns an error and does not panic or hang. Use `FreeRtos::delay_ms` for every wait.
  - Use `epd-waveshare` if the crate's version builds with the `embedded-hal` the HAL provides and has partial update for this controller. Otherwise write the driver here. **Do not write any controller command byte from memory.** Take every byte from the datasheet in `references/vendor/` or from the `epd-waveshare` source, and cite the file in a comment. If neither exists, stop.
  - Start SPI at 4 MHz, mode 0, and say in the note that it is a safe start, not a limit.
  - `bringup.rs` and a Cargo feature `bringup`: draw a full refresh of a border and the text `tallow desk`, then ten partial updates five seconds apart that change a counter in a corner, log each refresh's duration in milliseconds, and sleep the panel. `main.rs` runs it under that feature.
  - No `unsafe`. If the HAL needs it, stop and say where.
- **Done when:** `tools/mesh.sh desk-check` and `tools/mesh.sh desk-build` pass, and so does `desk-build` with `--features bringup` (pass cargo args through the way `cam-build` does, or add a `desk-bringup` command). **Code done, not run on hardware.** The bench check is [U9](user-actions.md#u9-flash-the-bring-up-image).
- **Stop if:** neither `epd-waveshare` nor the datasheet gives the controller's commands, or the HAL's SPI does not fit the crate's traits and an adapter would be more than about 40 lines.

## B6 Wi-Fi station and the HTTP server

- **Tier:** Grok 4.7 `xhigh`. It parses bytes off the network.
- **Needs:** B1, B2.
- **Read:** `firmware/cam/src/net.rs`, `firmware/cam/src/serve.rs`, the Wi-Fi join part of `firmware/cam/src/station.rs` (about 80 lines; `grep -n 'fn ' firmware/cam/src/station.rs`), [contract.md](contract.md), and `firmware/desk-core/src/status.rs`.
- **Files:** `firmware/desk-core/src/request.rs`, `firmware/desk-core/tests/request.rs`, `firmware/desk/src/net.rs`, `firmware/desk/src/serve.rs`, `firmware/desk/src/main.rs`.
- **Do:**
  - `request.rs` in `desk-core`, pure: `parse_head(buf: &[u8]) -> Head`, where `Head::{NeedMore, Bad(u16), Ok { method, path, content_length, bearer: Range }}`. The buffer limit is 2,048 bytes for the head. It accepts `HTTP/1.1` and `HTTP/1.0`, `GET` and `POST`, and the `Authorization` and `Content-Length` headers (names case-insensitive). It returns `Bad(400)` for a malformed request line, a header without a colon, or a head over the limit, `Bad(411)` for a POST with no `Content-Length`, `Bad(413)` for a length over 1024, and `Bad(400)` for `Transfer-Encoding`. It never indexes without a length check.
  - `net.rs`: join `tallow-iot` with the baked credentials, DHCP, hostname `tallow-desk-` plus the last three MAC bytes, reconnect on loss with a 1-second then 15-second backoff, and Wi-Fi power save at the **maximum modem** level (`WIFI_PS_MAX_MODEM`), since the unit may run on a battery. The station then wakes every few beacons instead of every one, so a POST waits a few hundred milliseconds for the access point's next wake-up. The contract allows 10 seconds, so that costs nothing. If the unit joins badly or drops, fall back to minimum modem and record why in the device note. Use a safe `esp-idf-svc` call if one exists. If only `sys::esp_wifi_set_ps` does it, one `unsafe` block in this file with a `SAFETY` comment saying why it is sound, as `firmware/cam/src/net.rs` does.
  - `serve.rs`: listen on 8090. One connection at a time, 3-second read timeout, close after one response. Read the head with `parse_head`, then exactly `content_length` bytes. Route as [contract.md](contract.md) says. Check the token with `token_ok` **before** parsing the body. Parse the body with `status::parse`. Publish the newest status to the main loop through `Arc<Mutex<Option<Status>>>` (latest wins), and record `last_post` time and a post counter for `/v1/health`. Never log the token, the header, or the body.
  - `main.rs`: start net and serve. Log the address once it is known.
- **Done when:** `tools/mesh.sh desk-check` and `tools/mesh.sh desk-build` pass. Sentence-named tests on `parse_head` cover: a good POST; a good GET; a head split across three reads (`NeedMore` then `Ok`); a head of 2,049 bytes; `Content-Length: 1025`; no `Content-Length`; `Transfer-Encoding: chunked`; a lowercase `authorization`; a header with no colon; a request line with no version; a NUL in the path; and 1,000 random byte strings that never panic (a fixed seed, no new dependency). **Code done, not run on hardware.**
- **Stop if:** the cam's `serve.rs` pattern cannot accept one connection at a time without blocking the join logic, or this needs a crate that is not named.

## B7 Main loop

- **Tier:** Grok 4.7 `med`.
- **Needs:** B3, B4, B5, B6.
- **Read:** `firmware/desk/src/main.rs`, `display.rs`, and `serve.rs` (public items only), `firmware/desk-core/src/policy.rs` (public items only).
- **Files:** `firmware/desk/src/main.rs`, `docs/devices/epaper-bt-node.md`.
- **Do:** Implement the state machine drawn above. On boot, draw a full refresh of `tallow desk` and `joining tallow-iot`. Every 500 ms take the newest status, call `on_status` if there is one, call `on_tick`, and when it returns a `Draw`, render, wake the panel, refresh, and sleep it. A display error is logged, counted, and retried at the next tick, never fatal. Log one line per draw: `draw <full|partial> <ms> ms seq <n>`, and one line a minute with heap and uptime. Nothing blocks for more than 5 seconds without a `delay_ms`. Keep the `bringup` feature working.
- **Done when:** `tools/mesh.sh desk-check` and `tools/mesh.sh desk-build` pass, and `tools/mesh.sh desk-size` shows the image inside the slot (report the figures). **Code done, not run on hardware.** The bench checks are [U10](user-actions.md#u10-flash-the-desk-image) and [P3](d-build.md#p3-status-path).
- **Stop if:** the main loop needs a thread other than the two this plan describes: the main thread, and the listener thread that `serve.rs` starts in B6 (a blocking `accept` cannot share the main loop). The stack sizes of both are set in `sdkconfig.defaults` and the thread builder, and the report gives the measured high-water marks.

## B8 Local button handling (optional)

- **Tier:** Grok 4.7 `med`.
- **Needs:** B7, and [U6](user-actions.md#u6-measure-the-button-nodes-optional) pasted into the device note. If the note holds no idle-level measurement, stop.
- **Read:** [a-hardware.md](a-hardware.md#optional-button-tap), the U6 measurement in `docs/devices/epaper-bt-node.md`, `firmware/desk-core/src/policy.rs` (public items).
- **Files:** `firmware/desk-core/src/buttons.rs`, `firmware/desk-core/tests/buttons.rs`, `firmware/desk/src/buttons.rs`, `firmware/desk/src/main.rs`, `docs/devices/epaper-bt-node.md`.
- **Do:** A pure debouncer in `desk-core`: 30 ms debounce, `Short` under 800 ms, `Long` at or over it, one event per press, `u32` clock with `wrapping_sub`. The firmware reads D0, D6, and D7 as inputs with the pull direction the measurement calls for. The only effects: a `Long` on play forces one Full refresh, at most once per 10 seconds and ignoring `min_full_interval_ms`; every other press is logged and does nothing. The unit never writes to the receiver's lines.
- **Done when:** `tools/mesh.sh desk-check` and `desk-build` pass. Tests cover bounce, a press at 799 and 800 ms, two buttons at once, and a clock wrap during a press. **Code done, not run on hardware.**
- **Stop if:** the measurement shows a node above 3.3 V and the note does not say how it is divided down.

## B9 Signed OTA (optional)

- **Tier:** Sonnet 5.5. It verifies a signature and writes flash.
- **Needs:** B7, and the user asking for it after [P5](d-build.md#p5-harden).
- **Do first:** write a one-page design in `docs/plans/2026-11-30-epaper-bt-node/b9-ota-design.md` and stop for the user. It chooses between reusing `tallow_mesh_core::ota` (a path dependency this plan otherwise forbids, plus a mount in `idf_s3`) and the cam's TCP push with its own signature check ([`firmware/cam/src/push.rs`](../../../firmware/cam/src/push.rs)), and says how `tools/mesh.sh ota-sign` learns a `desk` product, how rollback is enabled without the cam's otadata-erase trap, and what the 5-minute validity rule is here. No code until the user approves it.
