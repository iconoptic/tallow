# G: Later and optional

Each one waits for the user to say yes. None of them is needed to print.

## G1 Katapult: prepare only

- **Tier:** **Sonnet 5.5.** A wrong offset or a bad deployer bricks the bootloader. **Pi:** build (in `~/katapult` only).
- **Worth it only if** SD reflashes become a chore. They happen only when a Klipper update reports an MCU mismatch, and the SD route takes about five minutes.
- **Do:** clone `https://github.com/Arksine/katapult` on the Pi at a tagged release, and record the commit. Read its README, including the deployer section. menuconfig: STM32F103, 8 MHz crystal, Serial on USART1 PA10/PA9, 250000 baud, "Build Katapult deployment application" on. The application offset must equal Klipper's: **28KiB**, so C1's builds stay valid. If 28KiB is not offered, stop: rebuilding Klipper at another offset is a new decision. Build and copy `out/deployer.bin` to `data/printer/fw/katapult-<date>/` on `rustlan`. Write `KATAPULT.md` there with the offset, the future commands (`flashtool.py -d <by-id> -b 250000 -r`, then `-f klipper.bin`), and the recovery path.
- **GD32F303:** there are few reports for Katapult on this chip. With "Disable SWD at startup", recovery with an ST-Link needs **connect under reset** (hold NRST low while connecting). Write that into `KATAPULT.md`.
- **Stop:** do not flash. The user approves only with an ST-Link on hand. The deployer removes SD flashing, including going back to Marlin.

## G2 Mainsail's own webcam panel

- **Tier:** **Sonnet 5.5.** New auth surface. **Pi:** none.
- **Why it is not free:** Mainsail runs on the Pi's origin. An `<img>` there pointing at the panel's `/cams/<id>/stream` does not carry the panel's `SameSite=Strict` cookie, so it gets a login redirect.
- **Sketch, if approved:** a per-cam stream token (random, 32 bytes, stored `0600` under `data/panel/`, rotated from Settings) valid only for `GET /cams/<printer-cam>/stream`, compared in constant time, and logged with a hit count. Mainsail's webcam URL is `http://<rustlan>/cams/<id>/stream?k=<token>`. Run `constant-time-analysis` on the compare.
- **Alternative:** none. tallow's `/printer` page already shows the cam (F3).

## G3 Obico on `rustlan`

- **Tier:** Grok 4.7 `high` for the compose file and the firewall note. Sonnet 5.5 for the review. **Pi:** none for the server. Installing `moonraker-obico` on the Pi is the user's step.
- Self-hosted Obico server in rootless Podman on `rustlan`. It needs the cam stream: point it at the panel cam route with a G2 token, or skip it until G2 exists. Report CPU and GPU needs before anything is deployed. The Pi's allowlist does not change: the plugin on the Pi dials out to `rustlan`.
- `moonraker-obico` defaults to Obico's cloud. The config must name the `rustlan` server, and nothing else.

## G4 Mobileraker

Not recommended. Its push notifications go through Firebase, a vendor cloud. If wanted, the companion can run with notifications off, as a LAN app. The phone would then have to be on the Pi's allowlist, against S1.

## G5 Card image

- **Tier:** Grok 4.7 `low`. **Pi:** none.
- After E1, `tools/printer_card_backup.sh` (on `rustlan`, run by the user with the card in a reader) writes the 32 GB card to `data/printer/card-<date>.img.zst` at mode `0600`, and refuses to overwrite. The image holds the Pi's SSH host keys and `moonraker.conf`, so it never leaves `data/`.
