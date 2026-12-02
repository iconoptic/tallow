# Your steps

Agents cannot see or touch the printer. These are yours. Each one says what to write down and where.

## U0 Checks at the printer (15 minutes)

Write the answers into `printer/ender3/MEASURED.md` once A2 has made it, or paste them into chat for the agent to write. D2 reads only that file for measured values.

- [x] **MCU:** GD32F303 (2026-11-18).
- [X] **Machine:** Ender 3, not an Ender 3 Pro (2026-11-18). Hotend, extruder, and bed size not stated.
- [X] **Probe:** CR Touch genuine. It plugs into the 5-pin header (confirmed).
- [ ] **Z endstop switch:** still plugged in, or removed. If it is still plugged in, it stays plugged in and unused.
- [ ] **Probe offset:** X and Y from nozzle tip to probe pin, in mm. Left of the nozzle is negative X, and in front of it is negative Y.
- [ ] **Bed screw positions:** X and Y of the four knob centres, measured with the nozzle over each (jog with the LCD before the flash and read the position).
- [ ] **Marlin backup:** photograph the About screen, the Z offset, and e-steps.
- [X] **Network:** There is an Ethernet drop near the printer. IP has been pinned to 192.168.86.50.
- [X] **Slicer workstation:** the slicer runs on rustlan.
- [ ] **Cards:** list every microSD you have and its size.
- [X] **Data cable:** plugged into the Pi. `tools/printer.sh status` saw `usb-1a86_USB_Serial-if00-port0` (2026-11-18).

## U1 Image the Pi

1. Raspberry Pi Imager → Other specific-purpose OS → 3D printing → **MainsailOS (64-bit)** for the Pi 4, onto the 32 GB card.
2. In the imager's settings: hostname `tallow-printer`, your SSH public key (no password login), user name of your choice, **no Wi-Fi** (Ethernet). Set the locale and timezone.
3. Boot it on Ethernet. Give it a DHCP reservation on your house router, and write the address in `MEASURED.md`.
4. Run `ssh <user>@tallow-printer true` from `rustlan` once, so the host key is known.

## U2 Run the hardening script on the Pi

After B1. Copy the script over and run it:

```bash
scp printer/pi/harden.sh <user>@tallow-printer:
ssh -t <user>@tallow-printer sudo ./harden.sh --allow <rustlan-ip> --allow <slicer-ip>
```

B2 is done (2026-11-18). `tools/printer.sh status` exits 0 ([b-pi-host.md](b-pi-host.md)).

## U3 Prepare the flash card

Done on archelo, not rustlan (rustlan has no card reader). The sacrificial 32 GB card is `/dev/sda` there, and the script and firmware are staged in `~/printer-flash/`. It needs your sudo password, so you run it:

```bash
ssh -t btgrant@192.168.86.48
lsblk -o NAME,SIZE,RM,TRAN,MODEL      # sda: 28.9G, RM 1, usb
cd ~/printer-flash && sudo ./printer_flashcard.sh /dev/sda ender3-20261118-1908.bin
sudo eject /dev/sda
```

The script is `tools/printer_flashcard.sh` and carries its own safety checks. The card ends up with one 4 GiB FAT32 partition and exactly one file ([Firmware build](../../devices/creality-ender3-v422.md#firmware-build)). No board was flashed.

## U4 Flash the board once, by SD card

1. Printer off, USB unplugged. Card in. Power on. Wait 60 seconds. The LCD stays blank: Marlin is gone.
2. Power off. Card out. USB back in. Power on.
3. Success shows up in E1 step 1, not on the LCD.

If E1 step 1 cannot connect, have the agent rebuild with a new file name (C1) and reformat the card.

## U5 Stop the 5 V backfeed

Before E1. Use a USB cable or a "USB power blocker" adapter with the 5 V line cut, or put a strip of Kapton over the 5 V pin (pin 1, the outermost) of the cable's USB-A plug. Check: with the printer's PSU off, the LCD stays dark while the cable is plugged in.

## U6 Bring-up at the printer

E1 is live. The Sonnet agent gives you one step at a time, and you paste each result back. Keep a hand on the power switch for the first homing. After each `SAVE_CONFIG`, run `tools/printer.sh pull` on `rustlan` and commit when you choose.

## U7 Mount the printer cam

Done 2026-11-19, differently: the cam is `printer-cam-0` with `place` `printer`, and it is on `/printer` already ([cam note](../../devices/keyestudio-mb0200-s3-cam.md#printer-cam)). Flashed in place 2026-11-20 and deployed; still yours: give the Pi a better power supply.

## Commands that are yours only

```bash
tools/printer.sh push        # writes the Pi's config (D3). Then FIRMWARE_RESTART in Mainsail when idle.
ssh -t ... sudo ./harden.sh  # B1, U2
```

Updates: in Mainsail, Machine → Update Manager, only when idle. If it then reports an MCU version mismatch, ask for C1 again and repeat U3–U4.
