# B: The Pi

MainsailOS gives Klipper, Moonraker, Mainsail, and nginx on first boot ([U1](user-actions.md#u1-image-the-pi)). These tasks lock it down and prove its state. Nothing here reinstalls the stack.

## B1 Pi hardening script

- **Tier:** Grok 4.7 `high`. **Pi:** none (the user runs it, [U2](user-actions.md#u2-run-the-hardening-script-on-the-pi)).
- **Files:** new `printer/pi/harden.sh`, new `tools/tests/test_pi_harden.py`.
- **Why:** nginx proxies Mainsail's `/websocket` to Moonraker from `127.0.0.1`, which Moonraker always trusts. So whoever reaches port 80 can drive the printer. The firewall on the Pi is the gate, and `trusted_clients` is the second line.
- **Do:** one script, `bash`, `set -euo pipefail`, idempotent, a usage header in the style of `tools/setup_iot_ap.sh`. Requires root, and refuses with a message otherwise. Arguments: `--allow <ipv4>` (one or more, required), `--dry-run` (print what it would change). It:
  1. Refuses any `--allow` that is not a single IPv4 address, or that is in `10.87.0.0/24`.
  2. Writes `/etc/nftables.d/tallow-printer.nft` (or `/etc/nftables.conf` if MainsailOS has no include directory: check first and say which) with one `inet tallow_printer` table: input policy drop, accept `lo`, established/related, ICMP echo, DHCP client replies, and TCP 22, 80, 7125 from the allow set only. Output accept. Enables `nftables.service`.
  3. Rewrites the `[authorization]` `trusted_clients` in `~<user>/printer_data/config/moonraker.conf` to `127.0.0.1` plus each `--allow` address as `/32`. It keeps the other options in that section, keeps a backup `moonraker.conf.pre-tallow` once, and does not touch other sections. `cors_domains` stays as MainsailOS wrote it.
  4. Disables Wi-Fi and Bluetooth (`dtoverlay=disable-wifi` and `dtoverlay=disable-bt` in `/boot/firmware/config.txt`, or `/boot/config.txt` on older images: detect which). Prints "reboot needed" when it changed either.
  5. Makes sure `unattended-upgrades` is not installed or is disabled, and prints which.
  6. Sets `PasswordAuthentication no` in an `/etc/ssh/sshd_config.d/` drop-in. Before it reloads sshd, it checks that at least one `authorized_keys` line exists for the login user, and refuses otherwise.
  7. Does not restart Moonraker or Klipper, and does not reboot. Prints the commands for the user.
- **Test:** run the script's pure functions (address checks, the moonraker.conf rewrite) on fixtures in a temp dir. Factor them so `harden.sh --self-test <dir>` exercises them without root. Cover: a `10.87.0.5` allow is refused; `10.0.0.0/8` in the old `trusted_clients` is gone after the rewrite; the other `[authorization]` options and other sections survive byte for byte; a second run changes nothing.
- **Done when:** `bash -n printer/pi/harden.sh` passes, `shellcheck printer/pi/harden.sh` is clean if `shellcheck` is installed (say if it is not), and the test passes inside `tools/mesh.sh check --fast`.
- **Stop if:** a step needs a package MainsailOS might not have, other than `nftables`. Name it.

**Done (2026-11-18).** `bash -n printer/pi/harden.sh` passed. `shellcheck` is not installed. `.venv/bin/python -m unittest -v tools/tests/test_pi_harden.py tools/tests/test_printer_tool.py` printed `Ran 8 tests` and `OK`. `tools/mesh.sh check --fast` runs those tests (the script syntax step prints `ok`, including `printer/pi/harden.sh`) and then stops in `cargo fmt --check` on `firmware/cam/src/station.rs`, the same failure A2 recorded. This Pi has no `/etc/nftables.d`. The script writes `/etc/nftables.conf` and says so.

## B2 Pi verify command

- **Tier:** Grok 4.7 `med`. **Pi:** read.
- **Needs:** B1, U1, U2, and a filled `PRINTER_ADDR` and `PRINTER_SSH_USER`.
- **Files:** `tools/printer.sh` (`status`), `docs/devices/creality-ender3-v422.md` (`## Host`), `printer/ender3/host.env` (`KLIPPER_COMMIT`).
- **Do:** `tools/printer.sh status` runs, over one SSH session, read-only commands only:
  - `systemctl is-active klipper moonraker nginx nftables`
  - `curl -s http://127.0.0.1:7125/server/info` → `klippy_state` (expect `error` or `startup` before the flash: that is fine)
  - `git -C ~/klipper describe --tags --always` and `git -C ~/klipper rev-parse HEAD`
  - `ls -l /dev/serial/by-id/`
  - `vcgencmd get_throttled`
  - `systemctl is-active log2ram` (report, do not fail)
  - `nft list table inet tallow_printer` (present or not)
  - the `trusted_clients` lines from `moonraker.conf`
  It prints one line per check as `ok`, `warn`, or `FAIL`. FAIL means: a service other than log2ram is down, throttled is not `0x0`, the nft table is missing, or a `trusted_clients` entry is wider than `/32` other than `127.0.0.1`. It exits 1 on any FAIL.
- From `rustlan`, also check that Mainsail answers: `curl -s -o /dev/null -w '%{http_code}' http://$PRINTER_ADDR/` should be `200`.
- Write the Klipper commit into `host.env`. Write the results, dated, into the device note's `## Host`. If `/dev/serial/by-id/` shows a `usb-1a86_USB_Serial*` entry, write it to `PRINTER_SERIAL`. It shows up under Marlin too, so it only proves the cable carries data.
- **Done when:** `tools/printer.sh status` exits 0 against the real Pi, and the output is in your report.

**Done (2026-11-18).** After U2, `tools/printer.sh status` exited 0:

```text
ok   mainsail http 200
ok   klipper active
ok   moonraker active
ok   nginx active
ok   nftables active
warn log2ram inactive
ok   klippy_state error
ok   klipper v0.13.0-642-g77d5d942e 77d5d942ed2fb6d3f688114f68d236ccd391bda7
ok   throttled 0x0
ok   trusted_clients 127.0.0.1
ok   trusted_clients 192.168.86.3/32
warn serial missing
ok   nft table inet tallow_printer
```

`host.env` has `KLIPPER_COMMIT=77d5d942ed2fb6d3f688114f68d236ccd391bda7`. That run had no `/dev/serial/by-id/` entry. Later the same evening, after the printer was plugged in, `status` recorded one CH340 in `PRINTER_SERIAL` ([Host](../../devices/creality-ender3-v422.md#host)). An earlier run the same day failed before the host key was stored and before the firewall was applied.
