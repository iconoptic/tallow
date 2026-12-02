# Brother PT-D600

Label printer on this host's USB. It has no Wi-Fi and no Bluetooth, so it never joins `tallow-iot`. The panel page is the path from the house LAN. PC control is a 128-pin raster at 180 dpi, or 180×360, and a full cut. The keyboard, frames, and onboard layouts stay on the device. This model has no half-cut.

## This unit

Read from the USB descriptor on 2026-12-01, bus `3-12.1`.

| Field | Value |
| --- | --- |
| Product | PT-D600 |
| Manufacturer | Brother |
| USB id | `04f9:2074` |
| Serial | `000H7Z692443` |
| Node | `/dev/usb/lp0` |
| Tape | 12 mm laminated (`media type 0x01`) |

A direct raster job that day did not use the print-info header. The printer then reported error `0x0100` (wrong media) and kept that status. No proof label was sent after that. Clear the printer before the page will print: a non-zero error status returns 409 and sends nothing to the head.

## Panel

`/labels`. Menu tile Labels (`app/menu_page.html`). Page `app/labels_page.html`. `GET /api/labels` and `POST /api/labels`.

The house LAN cookie can see the page and the API. `GET /labels` without a cookie is 303 to `/login`. `GET /api/labels` and `POST /api/labels` without a cookie are 401 `{"detail":"login"}`. The agent socket answers 404 `{"detail":"not found"}` for the page and both API methods. The broker allowlist was not extended.

A preview leaves the link unset (`host/tallowd/src/panel/mod.rs` calls `with_labels` only when it is not a preview). `GET` and `POST /api/labels` on a preview are 404 `the label printer is not set up`. A preview never opens the USB device.

The real panel builds the link there. The link is `host/tallowd/src/panel/labels.rs`. The codec is `host/tallow-ptouch`. It opens no USB device. The link opens `04f9:2074` with `nusb`, detaches `usblp` for the transfer, and attaches it again after. One call at a time holds the device.

`POST` sends `text` or `png` (base64), not both. `high_resolution` is optional and defaults to false. `copies` is optional, 1–5, and defaults to 1. Each copy is its own raster and its own full cut. A PNG is scaled so its height matches the cassette and dithered. Text is one line in a built-in 5×7 face, letters, digits, space, and `.,-/:` .

The panel user cannot open the USB device until `tools/setup_pt_d600.sh` has been run and that user has logged in again. The script was not run. The live panel binary was not restarted. `tools/deploy_panel.sh` was not run.

## Commands

`host/tallow-ptouch`. A job is 100 zero bytes, `ESC @`, raster mode `ESC i a 01`, `ESC i K` with the auto-cut bit (and the high-resolution bit when asked), PackBits `M 02`, `ESC i z` with `n1 = 0x86` and the width and type from the status, one PackBits `G` line per column, and `0x1A`. High resolution sends each line twice. The bytes follow the PT-P710BT family, which is the sequence a D600 accepts.
