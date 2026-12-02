#!/usr/bin/env python3
"""BLE control and discovery for the Klipsch Flexus Core 100 (docs/devices/klipsch-flexus-core-100.md).

The panel path is ``serve`` (``/soundbar``). The 2026-11-30 listen is what that page writes.
LE Audio ``volume`` still answers on its own service and is not what the page steps.
Power, night, EQ, and ``f24`` are not commands. ``snapshot``, ``diff``, and ``watch`` are for a
later listen of those. ``e8`` is never written.

  klipsch_ble.py volume                    read setting and mute
  klipsch_ble.py volume set 120            absolute 0-255
  klipsch_ble.py volume up|down|mute|unmute
  klipsch_ble.py snapshot -o off.json      read every readable characteristic
  klipsch_ble.py diff off.json on.json     what changed between two snapshots
  klipsch_ble.py watch --seconds 90        print every notification (press remote buttons now)
  klipsch_ble.py write <uuid> <hex>        raw write to one characteristic (vendor probing)
  klipsch_ble.py serve                     one held link for the panel (JSON lines on stdin/stdout)

`serve` is the path the panel uses. A 2026-11-30 listen showed the remote stepping
`da6d0fa2` (volume), flipping `da6d0fa3` (mute), writing `da6d0fd2` as `<id> 00`
(1 TV, 2 BT, 3 digital, 5 USB), walking `da6d0f26` through 0–3, and flipping
`da6d0fb2`. `e8` is never written. The process exits after 90 s with no command, and when the bar drops the link,
so the panel can open a new one. A closed page still lets go of the adapter.

The serial string and the Coordinated Set SIRK are never read or printed.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import sys
import time

from bleak import BleakClient, BleakScanner

DEFAULT_ADDR = "DC:00:00:11:A0:38"
DEFAULT_ADAPTER = "hci0"

VOLUME_STATE = "00002b7d-0000-1000-8000-00805f9b34fb"
VOLUME_CP = "00002b7e-0000-1000-8000-00805f9b34fb"
VOLUME_FLAGS = "00002b7f-0000-1000-8000-00805f9b34fb"

# Never read: serial number string, Coordinated Set SIRK.
SECRET = {
    "00002a25-0000-1000-8000-00805f9b34fb",
    "00002b84-0000-1000-8000-00805f9b34fb",
}

# VCS control point opcodes (Volume Control Service 1.0, 3.3).
OP = {"down": 0x00, "up": 0x01, "unmute_down": 0x02, "unmute_up": 0x03, "set": 0x04, "unmute": 0x05, "mute": 0x06}

# Vendor characteristics the 2026-11-30 remote listen moved. `e8` is the Fives
# factory-reset write and is intentionally absent.
BAR_VOLUME = "da6d0fa2-0d18-442c-babe-f85b5baa6f11"
BAR_MUTE = "da6d0fa3-0d18-442c-babe-f85b5baa6f11"
BAR_INPUT = "da6d0fd2-0d18-442c-babe-f85b5baa6f11"
BAR_DIALOG = "da6d0f26-0d18-442c-babe-f85b5baa6f11"
BAR_PLAY = "da6d0fb2-0d18-442c-babe-f85b5baa6f11"
BAR_NEXT = "da6d0fb3-0d18-442c-babe-f85b5baa6f11"
BAR_PREV = "da6d0fb4-0d18-442c-babe-f85b5baa6f11"
BAR_FIELDS = (BAR_VOLUME, BAR_MUTE, BAR_INPUT, BAR_DIALOG, BAR_PLAY)
INPUT_IDS = frozenset({1, 2, 3, 5})
SERVE_IDLE = 90.0


def decode_bar(uuid: str, data: bytes):
    """One notified or read value, or None when the bytes are not that field."""
    if not data:
        return None
    if uuid == BAR_MUTE:
        return bool(data[0])
    if uuid in (BAR_VOLUME, BAR_INPUT, BAR_DIALOG, BAR_PLAY):
        return data[0]
    return None


def plan(line: str, volume: int) -> tuple[str, bytes] | None:
    """The write for one panel command. None reports state and writes nothing.

    `volume` is the byte last read from the bar. Raises ValueError for a command
    this bar's listen did not justify.
    """
    parts = line.strip().split()
    if not parts or parts == ["status"]:
        return None
    if parts == ["volume", "up"]:
        return BAR_VOLUME, bytes([min(255, volume + 1)])
    if parts == ["volume", "down"]:
        return BAR_VOLUME, bytes([max(0, volume - 1)])
    if len(parts) == 2 and parts[0] == "volume" and parts[1].isdigit():
        level = int(parts[1])
        if level > 255:
            raise ValueError("volume is 0-255")
        return BAR_VOLUME, bytes([level])
    if parts == ["mute", "1"]:
        return BAR_MUTE, b"\x01"
    if parts == ["mute", "0"]:
        return BAR_MUTE, b"\x00"
    if len(parts) == 2 and parts[0] == "input" and parts[1].isdigit() and int(parts[1]) in INPUT_IDS:
        return BAR_INPUT, bytes([int(parts[1]), 0])
    if len(parts) == 2 and parts[0] == "dialog" and parts[1] in {"0", "1", "2", "3"}:
        return BAR_DIALOG, bytes([int(parts[1])])
    if parts == ["play"]:
        return BAR_PLAY, b"\x01"
    if parts == ["next"]:
        return BAR_NEXT, b"\x00"
    if parts == ["prev"]:
        return BAR_PREV, b"\x00"
    raise ValueError("unknown command")


def bar_state(values: dict[str, bytes]) -> dict:
    """The JSON object `serve` prints. Missing fields stay out rather than guessing."""
    state: dict = {"ok": True}
    names = {
        BAR_VOLUME: "volume",
        BAR_MUTE: "mute",
        BAR_INPUT: "input",
        BAR_DIALOG: "dialog",
        BAR_PLAY: "play",
    }
    for uuid, name in names.items():
        decoded = decode_bar(uuid, values.get(uuid, b""))
        if decoded is not None:
            state[name] = decoded
    return state


def parse_volume(b: bytes) -> dict:
    return {"setting": b[0], "mute": bool(b[1]), "counter": b[2]}


async def connect(addr: str, adapter: str, timeout: float) -> BleakClient:
    dev = await BleakScanner.find_device_by_address(addr, timeout=timeout, bluez={"adapter": adapter})
    if dev is None:
        sys.exit(f"{addr} not heard on {adapter} in {timeout:.0f}s")
    client = BleakClient(dev, bluez={"adapter": adapter})
    await client.connect()
    return client


async def cmd_volume(client: BleakClient, args) -> None:
    state = parse_volume(await client.read_gatt_char(VOLUME_STATE))
    if args.action is None:
        print(json.dumps(state))
        return
    if args.action == "set":
        if args.value is None or not 0 <= args.value <= 255:
            sys.exit("set needs a value 0-255")
        payload = bytes([OP["set"], state["counter"], args.value])
    else:
        payload = bytes([OP[args.action], state["counter"]])
    await client.write_gatt_char(VOLUME_CP, payload, response=True)
    await asyncio.sleep(0.3)
    print(json.dumps({"before": state, "after": parse_volume(await client.read_gatt_char(VOLUME_STATE))}))


async def cmd_snapshot(client: BleakClient, args) -> None:
    out = {"address": args.address, "taken": time.strftime("%Y-%m-%dT%H:%M:%S"), "chars": {}}
    for svc in client.services:
        for ch in svc.characteristics:
            if "read" not in ch.properties or ch.uuid in SECRET:
                continue
            try:
                val = (await client.read_gatt_char(ch)).hex(" ")
            except Exception as e:  # noqa: BLE001 - record and continue; some chars refuse reads
                val = f"error: {e}"
            out["chars"][f"{ch.uuid}@{ch.handle}"] = {"service": svc.uuid, "props": ch.properties, "value": val}
    text = json.dumps(out, indent=2)
    if args.out:
        with open(args.out, "w") as f:
            f.write(text + "\n")
        print(f"{len(out['chars'])} characteristics -> {args.out}")
    else:
        print(text)


def cmd_diff(args) -> None:
    a = json.load(open(args.a))["chars"]
    b = json.load(open(args.b))["chars"]
    same = 0
    for key in sorted(set(a) | set(b)):
        va, vb = a.get(key, {}).get("value"), b.get(key, {}).get("value")
        if va == vb:
            same += 1
            continue
        print(f"{key}\n  - {va}\n  + {vb}")
    print(f"({same} unchanged)")


async def cmd_watch(client: BleakClient, args) -> None:
    t0 = time.monotonic()
    last: dict[str, str] = {}

    def handler(ch, data: bytearray) -> None:
        key = f"{ch.uuid}@{ch.handle}"
        val = bytes(data).hex(" ")
        tag = "" if last.get(key) != val else " (repeat)"
        last[key] = val
        extra = f"  volume={parse_volume(bytes(data))}" if ch.uuid == VOLUME_STATE else ""
        print(f"{time.monotonic() - t0:7.2f}s {key}  {val}{tag}{extra}", flush=True)

    n = 0
    for svc in client.services:
        for ch in svc.characteristics:
            if ("notify" in ch.properties or "indicate" in ch.properties) and ch.uuid not in SECRET:
                try:
                    await client.start_notify(ch, handler)
                    n += 1
                except Exception as e:  # noqa: BLE001
                    print(f"skip {ch.uuid}@{ch.handle}: {e}", file=sys.stderr)
    print(f"listening on {n} characteristics for {args.seconds}s; press remote buttons now", flush=True)
    await asyncio.sleep(args.seconds)


def emit(payload: dict) -> None:
    print(json.dumps(payload), flush=True)


async def read_bar(client: BleakClient) -> dict[str, bytes]:
    return {uuid: bytes(await client.read_gatt_char(uuid)) for uuid in BAR_FIELDS}


async def cmd_serve(client: BleakClient, _args) -> None:
    values = await read_bar(client)
    disconnected = asyncio.Event()

    def on_disconnect() -> None:
        disconnected.set()

    client.set_disconnected_callback(on_disconnect)

    def on_notify(char, data: bytearray) -> None:
        if char.uuid in values:
            values[char.uuid] = bytes(data)

    for uuid in BAR_FIELDS:
        await client.start_notify(uuid, on_notify)
    emit(bar_state(values))
    loop = asyncio.get_running_loop()
    reader = asyncio.StreamReader()
    await loop.connect_read_pipe(lambda: asyncio.StreamReaderProtocol(reader), sys.stdin)
    while client.is_connected and not disconnected.is_set():
        read = asyncio.create_task(reader.readline())
        gone = asyncio.create_task(disconnected.wait())
        done, pending = await asyncio.wait(
            {read, gone}, timeout=SERVE_IDLE, return_when=asyncio.FIRST_COMPLETED
        )
        for task in pending:
            task.cancel()
        if pending:
            await asyncio.gather(*pending, return_exceptions=True)
        if read not in done or disconnected.is_set():
            return
        line = read.result()
        if not line:
            return
        try:
            text = line.decode().strip()
            action = plan(text, int(bar_state(values).get("volume", 0)))
        except ValueError as exc:
            emit({"ok": False, "error": str(exc)})
            continue
        if action is not None:
            uuid, payload = action
            await client.write_gatt_char(uuid, payload, response=True)
            if uuid in values:
                values[uuid] = bytes(await client.read_gatt_char(uuid))
            else:
                values.update(await read_bar(client))
        emit(bar_state(values))


async def cmd_write(client: BleakClient, args) -> None:
    data = bytes.fromhex(args.hex.replace(" ", ""))
    await client.write_gatt_char(args.uuid, data, response=not args.no_response)
    print(f"wrote {data.hex(' ')} to {args.uuid}")


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--address", default=DEFAULT_ADDR)
    p.add_argument("--adapter", default=DEFAULT_ADAPTER)
    p.add_argument("--scan-timeout", type=float, default=15.0)
    sub = p.add_subparsers(dest="cmd", required=True)
    v = sub.add_parser("volume")
    v.add_argument("action", nargs="?", choices=["set", "up", "down", "mute", "unmute"])
    v.add_argument("value", nargs="?", type=int)
    s = sub.add_parser("snapshot")
    s.add_argument("-o", "--out")
    d = sub.add_parser("diff")
    d.add_argument("a")
    d.add_argument("b")
    w = sub.add_parser("watch")
    w.add_argument("--seconds", type=float, default=60.0)
    wr = sub.add_parser("write")
    wr.add_argument("uuid")
    wr.add_argument("hex")
    wr.add_argument("--no-response", action="store_true")
    sub.add_parser("serve")
    args = p.parse_args()

    if args.cmd == "diff":
        cmd_diff(args)
        return

    async def run() -> None:
        client = await connect(args.address, args.adapter, args.scan_timeout)
        try:
            await {
                "volume": cmd_volume,
                "snapshot": cmd_snapshot,
                "watch": cmd_watch,
                "write": cmd_write,
                "serve": cmd_serve,
            }[args.cmd](
                client, args
            )
        finally:
            await client.disconnect()

    asyncio.run(run())


if __name__ == "__main__":
    main()
