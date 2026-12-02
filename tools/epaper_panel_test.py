#!/usr/bin/env python3
"""Bench test for the 1.54" 200x200 b/w e-paper module, run ON a Raspberry Pi.

Pi side only: needs spidev and lgpio (both ship on MainsailOS) and SPI enabled
(/dev/spidev0.0). It installs nothing and writes no file on the Pi. Run it from
here without copying it:

    ssh btgrant@192.168.86.50 python3 - probe   < tools/epaper_panel_test.py
    ssh btgrant@192.168.86.50 python3 - pattern < tools/epaper_panel_test.py

Wiring (Waveshare HAT layout, BCM numbers, header pin in brackets):
    VCC 3V3 [1]   GND [6]   DIN GPIO10 [19]   CLK GPIO11 [23]   CS GPIO8 CE0 [24]
    DC GPIO25 [22]   RST GPIO17 [11]   BUSY GPIO24 [18]
Override any pin with --dc, --rst, --busy.

Commands:
    probe     Writes nothing. Reads BUSY with the Pi's pull-down, then pull-up. A
              line the module drives gives the same level both times; a floating
              line follows the pull. That shows the module is wired and powered.
    clear     Full refresh to white.
    pattern   Full refresh to an asymmetric test pattern (see PATTERN below).
    --blind   With clear or pattern: ignore BUSY and wait fixed times. For a BUSY wire
              that is missing or on another pin.

The controller is not identified (SSD1681 vs the older SSD1608/IL3829), so
--controller picks the init. SSD1681 is the default and is what the Waveshare
1.54" V2 and GDEH0154D67 use. The SSD1608 init and its LUT are from memory of the
Waveshare V1 driver and are unverified. The panel is put into deep sleep at the
end of every refresh, which is what the datasheet asks for.

PATTERN, as seen with the 8-pin header at the top: a 4 px frame; a solid 40 px
square top-left; an outline square top-right; a checkerboard bottom-left; a solid
square bottom-right; horizontal bars of growing pitch in the middle band. If it
is mirrored or rotated, the data-entry mode (0x11) is the thing to change.
"""
import argparse
import sys
import time

W = H = 200
ROW = W // 8


def build_image(kind):
    """Return H*ROW bytes, MSB first, 1 = white, 0 = black."""
    px = [[1] * W for _ in range(H)]  # 1 = white

    def rect(x0, y0, x1, y1, v):
        for y in range(max(0, y0), min(H, y1)):
            for x in range(max(0, x0), min(W, x1)):
                px[y][x] = v

    if kind == "pattern":
        rect(0, 0, W, 4, 0)
        rect(0, H - 4, W, H, 0)
        rect(0, 0, 4, H, 0)
        rect(W - 4, 0, W, H, 0)
        rect(10, 10, 50, 50, 0)  # solid, top-left
        rect(W - 50, 10, W - 10, 50, 0)  # outline, top-right
        rect(W - 47, 13, W - 13, 47, 1)
        for y in range(H - 58, H - 10):  # checkerboard, bottom-left
            for x in range(10, 58):
                px[y][x] = 0 if ((x - 10) // 8 + (y - (H - 58)) // 8) % 2 == 0 else 1
        rect(W - 50, H - 50, W - 10, H - 10, 0)  # solid, bottom-right
        y = 70
        for pitch in (1, 2, 3, 4, 6, 8):  # bars, thin to thick
            rect(30, y, W - 30, y + pitch, 0)
            y += pitch * 2 + 2
    elif kind != "clear":
        raise ValueError(kind)
    out = bytearray()
    for row in px:
        for i in range(0, W, 8):
            b = 0
            for bit in row[i : i + 8]:
                b = (b << 1) | bit
            out.append(b)
    return bytes(out)


class Panel:
    def __init__(self, dc, rst, busy, speed, controller, blind=False):
        import lgpio
        import spidev

        self.lg = lgpio
        self.dc, self.rst, self.busy_pin = dc, rst, busy
        self.controller = controller
        self.blind = blind
        self.h = lgpio.gpiochip_open(0)
        lgpio.gpio_claim_output(self.h, dc, 0)
        lgpio.gpio_claim_output(self.h, rst, 1)
        lgpio.gpio_claim_input(self.h, busy, lgpio.SET_PULL_DOWN)
        self.spi = spidev.SpiDev()
        self.spi.open(0, 0)
        self.spi.max_speed_hz = speed
        self.spi.mode = 0

    def close(self):
        try:
            self.spi.close()
        finally:
            for pin in (self.dc, self.rst, self.busy_pin):
                try:
                    self.lg.gpio_free(self.h, pin)
                except Exception:
                    pass
            self.lg.gpiochip_close(self.h)

    def cmd(self, c, *data):
        self.lg.gpio_write(self.h, self.dc, 0)
        self.spi.writebytes([c])
        if data:
            self.data(bytes(data))

    def data(self, buf):
        self.lg.gpio_write(self.h, self.dc, 1)
        for i in range(0, len(buf), 4096):
            self.spi.writebytes2(buf[i : i + 4096])

    def wait_busy(self, what, limit=15.0):
        """BUSY is high while the controller works. Returns seconds waited."""
        if self.blind:  # BUSY not readable: wait a fixed time instead
            time.sleep(4.0 if what == "refresh" else 0.5)
            print(f"  {what}: blind wait, BUSY ignored")
            return 0.0
        t0 = time.monotonic()
        while self.lg.gpio_read(self.h, self.busy_pin):
            if time.monotonic() - t0 > limit:
                raise TimeoutError(f"BUSY still high {limit:.0f} s after {what}")
            time.sleep(0.01)
        dt = time.monotonic() - t0
        print(f"  {what}: BUSY low after {dt:.2f} s")
        return dt

    def reset(self):
        for level, ms in ((1, 20), (0, 5), (1, 20)):
            self.lg.gpio_write(self.h, self.rst, level)
            time.sleep(ms / 1000)

    def init(self):
        self.reset()
        # A controller that is awake and wired holds BUSY high briefly after reset or
        # SWRESET. Not seeing it is a finding, not an error.
        self.cmd(0x12)
        time.sleep(0.01)
        self.wait_busy("software reset", 5)
        if self.controller == "ssd1681":
            self.cmd(0x01, 0xC7, 0x00, 0x00)  # 200 gates
            self.cmd(0x3C, 0x05)  # border
            self.cmd(0x18, 0x80)  # internal temperature sensor
            self.cmd(0x11, 0x03)  # X and Y increment
        else:
            self.cmd(0x01, 0xC7, 0x00, 0x00)
            self.cmd(0x0C, 0xD7, 0xD6, 0x9D)  # booster soft start
            self.cmd(0x2C, 0xA8)  # VCOM
            self.cmd(0x3A, 0x1A)  # dummy line period
            self.cmd(0x3B, 0x08)  # gate time
            self.cmd(0x3C, 0x03)
            self.cmd(0x11, 0x03)
            self.cmd(
                0x32,
                *[0x02, 0x02, 0x01, 0x11, 0x12, 0x12, 0x22, 0x22, 0x66, 0x69,
                  0x69, 0x59, 0x58, 0x99, 0x99, 0x88, 0x00, 0x00, 0x00, 0x00,
                  0xF8, 0xB4, 0x13, 0x51, 0x35, 0x51, 0x51, 0x19, 0x01, 0x00],
            )

    def show(self, img):
        self.cmd(0x44, 0x00, ROW - 1)  # X, in bytes
        self.cmd(0x45, 0x00, 0x00, H - 1, 0x00)  # Y
        self.cmd(0x4E, 0x00)
        self.cmd(0x4F, 0x00, 0x00)
        self.cmd(0x24)
        self.data(img)
        if self.controller == "ssd1681":
            self.cmd(0x26)  # the "previous" plane, so the next partial has a base
            self.data(img)
            self.cmd(0x22, 0xF7)  # full update, with the loaded waveform
        else:
            self.cmd(0x22, 0xC4)
        self.cmd(0x20)
        time.sleep(0.01)
        return self.wait_busy("refresh", 20)

    def sleep(self):
        self.cmd(0x10, 0x01)
        time.sleep(0.1)


def probe(args):
    import lgpio

    h = lgpio.gpiochip_open(0)
    try:
        seen = {}
        for name, flag in (("pull-down", lgpio.SET_PULL_DOWN), ("pull-up", lgpio.SET_PULL_UP)):
            lgpio.gpio_claim_input(h, args.busy, flag)
            time.sleep(0.05)
            seen[name] = lgpio.gpio_read(h, args.busy)
            lgpio.gpio_free(h, args.busy)
    finally:
        lgpio.gpiochip_close(h)
    print(f"BUSY (GPIO{args.busy}) reads {seen['pull-down']} with pull-down, {seen['pull-up']} with pull-up")
    if seen["pull-down"] != seen["pull-up"]:
        print("FLOATING: the line follows the Pi's pull. Nothing is driving it, so the module is")
        print("not wired to this pin, or is not powered. Check VCC, GND and BUSY.")
        return 1
    level = "high (busy or idle-high)" if seen["pull-down"] else "low (idle)"
    print(f"DRIVEN: the module holds the line {level}. It is wired and has power.")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("command", choices=("probe", "clear", "pattern"))
    ap.add_argument("--dc", type=int, default=25)
    ap.add_argument("--rst", type=int, default=17)
    ap.add_argument("--busy", type=int, default=24)
    ap.add_argument("--speed", type=int, default=2_000_000)
    ap.add_argument("--blind", action="store_true", help="ignore BUSY and use fixed delays")
    ap.add_argument("--controller", choices=("ssd1681", "ssd1608"), default="ssd1681")
    args = ap.parse_args()
    if args.command == "probe":
        return probe(args)
    img = build_image(args.command)
    panel = Panel(args.dc, args.rst, args.busy, args.speed, args.controller, args.blind)
    try:
        panel.init()
        panel.show(img)
        panel.sleep()
        print(f"done: {args.command} sent with {args.controller}. Look at the panel.")
    finally:
        panel.close()
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except TimeoutError as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        sys.exit(2)
