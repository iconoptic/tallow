#!/usr/bin/env python3
"""Push now-playing status to the desk unit.

The pure builders take no bus. ``BluezLink`` and ``MprisPlayers`` are the
real readers. They are not covered by the unit tests.

  desk_status.py init --device 10.87.0.49 --mac aa:bb:cc:dd:ee:ff
  desk_status.py once
  desk_status.py run

``init`` writes ``data/desk/config.json`` and ``desk_token`` in
``firmware/desk/secrets.yaml``. It prints neither file. Tests point the
root at a fixture with ``TALLOW_DESK_ROOT``.
"""

from __future__ import annotations

import argparse
import asyncio
import http.client
import ipaddress
import json
import os
import re
import secrets
import sys
import threading
import time
import unicodedata
from pathlib import Path

from dbus_fast import BusType, Message, MessageType, Variant
from dbus_fast.aio import MessageBus

PORT = 8090
POLL_S = 2.0
# BlueZ signals every RSSI change of every device it hears. One read a second is plenty.
MIN_READ_GAP_S = 1.0
HEARTBEAT_S = 15.0
POSITION_SLOP_S = 5.0
BACKOFF_S = (1, 2, 4, 8, 15)
TIMEOUT_S = 3
BODY_LIMIT = 1000
NET = ipaddress.ip_network("10.87.0.0/24")
BLUEZ_PLAYER = "org.mpris.MediaPlayer2.bluez"
MAC_RE = re.compile(r"^([0-9a-f]{2}:){5}[0-9a-f]{2}$")
LINKS = {"connected", "disconnected", "pairing", "unknown"}
PLAYBACK = {"Playing": "playing", "Paused": "paused", "Stopped": "stopped"}
MATCH = "type='signal',interface='org.freedesktop.DBus.Properties',member='PropertiesChanged'"


def desk_root() -> Path:
    override = os.environ.get("TALLOW_DESK_ROOT")
    if override:
        return Path(override)
    return Path(__file__).resolve().parents[1]


def ascii_clean(text: str, limit: int = 96) -> str:
    """NFKD, drop marks, force printable ASCII, collapse whitespace, cut bytes."""
    if limit < 0:
        limit = 0
    normalized = unicodedata.normalize("NFKD", text)
    stripped = "".join(ch for ch in normalized if not unicodedata.combining(ch))
    cleaned = []
    for ch in stripped:
        code = ord(ch)
        cleaned.append(ch if 32 <= code <= 126 else "?")
    collapsed = re.sub(r"\s+", " ", "".join(cleaned)).strip()
    return collapsed.encode("ascii")[:limit].decode("ascii")


def _text(value) -> str:
    if value is None:
        return ""
    if isinstance(value, (list, tuple)):
        value = ", ".join("" if part is None else str(part) for part in value)
    return ascii_clean(str(value))


def _seconds(value) -> int | None:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return None
    if value < 0:
        return None
    return int(value // 1_000_000)


def _playback(status) -> str:
    if not isinstance(status, str):
        return "unknown"
    return PLAYBACK.get(status, "unknown")


def build_status(seq, link, player) -> dict:
    """One contract snapshot. ``player`` is an MPRIS dict, or None."""
    link_text = link if link in LINKS else "unknown"
    if not player:
        return {
            "v": 1,
            "seq": seq,
            "link": link_text,
            "playback": "unknown",
            "title": "",
            "artist": "",
            "album": "",
            "position_s": None,
            "duration_s": None,
            "volume_pct": None,
        }
    return {
        "v": 1,
        "seq": seq,
        "link": link_text,
        "playback": _playback(player.get("status")),
        "title": _text(player.get("title")),
        "artist": _text(player.get("artist")),
        "album": _text(player.get("album")),
        "position_s": _seconds(player.get("position_us")),
        "duration_s": _seconds(player.get("length_us")),
        "volume_pct": None,
    }


def _seen(player: dict) -> float:
    try:
        return float(player.get("seen") or 0)
    except (TypeError, ValueError):
        return 0.0


def choose_player(players: list[dict]) -> dict | None:
    """Playing, else paused, else the most recently seen. Skip the bluez remote."""
    usable = []
    for player in players:
        if not isinstance(player, dict):
            continue
        name = str(player.get("name") or "")
        if name.startswith(BLUEZ_PLAYER):
            continue
        usable.append(player)
    for player in usable:
        if player.get("status") == "Playing":
            return player
    for player in usable:
        if player.get("status") == "Paused":
            return player
    if not usable:
        return None
    return max(usable, key=_seen)


def _position_jumped(old, new, elapsed_s) -> bool:
    if old is None and new is None:
        return False
    if old is None or new is None:
        return True
    try:
        elapsed = float(elapsed_s)
    except (TypeError, ValueError):
        elapsed = 0.0
    if elapsed < 0:
        elapsed = 0.0
    return abs(new - (old + elapsed)) > POSITION_SLOP_S


def changed(prev, new, elapsed_s) -> bool:
    """True when a field other than seq or a predicted position moved.

    ``elapsed_s`` is how far ``position_s`` was expected to advance. The
    caller passes 0 when the previous snapshot was not playing.
    """
    if not isinstance(prev, dict) or not isinstance(new, dict):
        return True
    keys = set(prev) | set(new)
    for key in keys:
        if key in ("seq", "position_s"):
            continue
        if prev.get(key) != new.get(key):
            return True
    return _position_jumped(prev.get("position_s"), new.get("position_s"), elapsed_s)


def encode(status) -> bytes:
    body = json.dumps(status, separators=(",", ":"), ensure_ascii=True).encode("ascii")
    if len(body) > BODY_LIMIT:
        raise ValueError("status is over 1000 bytes")
    return body


def normalize_mac(text: str) -> str:
    mac = text.strip().lower()
    if MAC_RE.fullmatch(mac) is None:
        raise ValueError("MAC must look like aa:bb:cc:dd:ee:ff")
    return mac


def check_device(text: str) -> str:
    try:
        addr = ipaddress.ip_address(text.strip())
    except ValueError as exc:
        raise ValueError("device must be an address on 10.87.0.0/24") from exc
    if addr.version != 4 or addr not in NET:
        raise ValueError("device must be an address on 10.87.0.0/24")
    return str(addr)


def _write_private(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    try:
        os.write(fd, data)
    finally:
        os.close(fd)
    os.chmod(path, 0o600)


def write_desk_token(path: Path, token: str) -> None:
    """Replace a ``desk_token`` line or append one. Every other line stays."""
    original = path.read_text(encoding="utf-8") if path.exists() else ""
    replacement = f"desk_token: {token}\n"
    lines = original.splitlines(keepends=True)
    wrote = False
    out = []
    for line in lines:
        body = line.split(":", 1)[0].strip()
        if body == "desk_token" and not line.lstrip().startswith("#"):
            out.append(replacement)
            wrote = True
        else:
            out.append(line)
    if not wrote:
        if out and not out[-1].endswith("\n"):
            out[-1] = out[-1] + "\n"
        out.append(replacement)
    _write_private(path, "".join(out).encode("utf-8"))


def init_desk(root: Path, device: str, mac: str, force: bool = False) -> None:
    addr = check_device(device)
    receiver = normalize_mac(mac)
    config = root / "data" / "desk" / "config.json"
    secrets_path = root / "firmware" / "desk" / "secrets.yaml"
    if config.exists() and not force:
        raise ValueError("config already exists; pass --force to replace it")
    token = secrets.token_hex(16)
    directory = config.parent
    directory.mkdir(parents=True, exist_ok=True)
    os.chmod(directory, 0o700)
    payload = {
        "device": addr,
        "port": PORT,
        "token": token,
        "receiver_mac": receiver,
    }
    _write_private(config, (json.dumps(payload, indent=2) + "\n").encode("utf-8"))
    write_desk_token(secrets_path, token)


def load_config(root: Path) -> dict:
    path = root / "data" / "desk" / "config.json"
    if not path.is_file():
        raise ValueError("data/desk/config.json is missing")
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        raise ValueError("data/desk/config.json is not json") from exc
    if not isinstance(data, dict):
        raise ValueError("data/desk/config.json is not json")
    for key in ("device", "port", "token", "receiver_mac"):
        if key not in data:
            raise ValueError(f"data/desk/config.json is missing {key}")
    return data


class MemoryLink:
    def __init__(self, state: str = "disconnected"):
        self.state = state

    def read(self) -> str:
        return self.state


class MemoryPlayers:
    def __init__(self, players: list[dict] | None = None):
        self.players = list(players or [])

    def read(self) -> list[dict]:
        return list(self.players)


class WallClock:
    def __init__(self, wake: threading.Event):
        self.wake = wake

    def time(self) -> float:
        return time.monotonic()

    def sleep(self, seconds: float) -> None:
        if self.wake.wait(timeout=seconds):
            self.wake.clear()


class DeviceClient:
    def __init__(self, host: str, port: int, token: str, timeout: float = TIMEOUT_S):
        self.host = host
        self.port = port
        self.token = token
        self.timeout = timeout

    def post(self, body: bytes) -> int:
        return self._exchange("POST", "/v1/status", body, auth=True)

    def health(self) -> int:
        return self._exchange("GET", "/v1/health", None, auth=False)

    def _exchange(self, method: str, path: str, body: bytes | None, auth: bool) -> int:
        headers = {}
        if method == "POST":
            headers["Content-Type"] = "application/json"
        if auth:
            headers["Authorization"] = f"Bearer {self.token}"
        conn = http.client.HTTPConnection(self.host, self.port, timeout=self.timeout)
        try:
            conn.request(method, path, body=body, headers=headers)
            resp = conn.getresponse()
            resp.read()
            return resp.status
        except http.client.HTTPException as exc:
            # A garbled or cut-off reply is a down device to the loop, not a crash.
            raise ConnectionError(type(exc).__name__) from exc
        finally:
            conn.close()


def _wait(clock, last_post_at: float | None) -> None:
    gap = POLL_S
    if last_post_at is not None:
        remain = HEARTBEAT_S - (clock.time() - last_post_at)
        if 0 < remain < gap:
            gap = remain
    clock.sleep(gap)


def run_loop(link, players, client, clock, log, cycles: int | None = None) -> None:
    """POST on change and at least every 15s. Back off when the device is down.

    A 401 is logged once and pushing stops. The process keeps running so a
    user service does not restart onto the same token. After a refused or
    timed-out connection, the next POST waits until ``GET /v1/health`` answers.
    """
    seq = 0
    prev = None
    prev_at = clock.time()
    last_post_at = None
    backoff_i = 0
    waiting_health = False
    stopped_auth = False
    said_401 = False
    n = 0
    while cycles is None or n < cycles:
        n += 1
        force_post = False
        if waiting_health:
            try:
                code = client.health()
            except TimeoutError:
                log("timed out")
                clock.sleep(BACKOFF_S[min(backoff_i, len(BACKOFF_S) - 1)])
                backoff_i += 1
                continue
            except OSError:
                log("connection refused")
                clock.sleep(BACKOFF_S[min(backoff_i, len(BACKOFF_S) - 1)])
                backoff_i += 1
                continue
            if code != 200:
                log(f"status {code}")
                clock.sleep(BACKOFF_S[min(backoff_i, len(BACKOFF_S) - 1)])
                backoff_i += 1
                continue
            waiting_health = False
            backoff_i = 0
            force_post = True
        snapshot = build_status(seq, link.read(), choose_player(players.read()))
        elapsed = 0.0
        if isinstance(prev, dict) and prev.get("playback") == "playing":
            elapsed = clock.time() - prev_at
        due = prev is None or changed(prev, snapshot, elapsed)
        heartbeat = last_post_at is None or clock.time() - last_post_at >= HEARTBEAT_S
        if not stopped_auth and (due or heartbeat or force_post):
            body = encode(snapshot)
            try:
                code = client.post(body)
            except TimeoutError:
                log("timed out")
                waiting_health = True
                clock.sleep(BACKOFF_S[min(backoff_i, len(BACKOFF_S) - 1)])
                backoff_i += 1
                continue
            except OSError:
                log("connection refused")
                waiting_health = True
                clock.sleep(BACKOFF_S[min(backoff_i, len(BACKOFF_S) - 1)])
                backoff_i += 1
                continue
            if code == 401:
                if not said_401:
                    log("401 stopped")
                    said_401 = True
                stopped_auth = True
            else:
                if code != 200:
                    log(f"status {code}")
                prev = snapshot
                prev_at = clock.time()
                last_post_at = prev_at
                seq = (seq + 1) & 0xFFFFFFFF
                if code == 200:
                    backoff_i = 0
        _wait(clock, last_post_at)


def plain(value):
    if isinstance(value, Variant):
        return plain(value.value)
    if isinstance(value, dict):
        return {key: plain(item) for key, item in value.items()}
    if isinstance(value, list):
        return [plain(item) for item in value]
    return value


async def _add_match(bus) -> bool:
    reply = await bus.call(
        Message(
            destination="org.freedesktop.DBus",
            path="/org/freedesktop/DBus",
            interface="org.freedesktop.DBus",
            member="AddMatch",
            signature="s",
            body=[MATCH],
        )
    )
    return reply.message_type != MessageType.ERROR


def link_from_objects(objects, mac: str) -> str:
    """Link state from a BlueZ ``GetManagedObjects`` tree.

    The receiver can be known on more than one adapter. Connected on any of
    them is connected: a stale record on the other stick must not hide it.
    """
    if not isinstance(objects, dict):
        return "unknown"
    want = mac.upper()
    connected = False
    pairable = False
    for ifaces in objects.values():
        if not isinstance(ifaces, dict):
            continue
        adapter = ifaces.get("org.bluez.Adapter1") or {}
        if isinstance(adapter, dict) and adapter.get("Pairable") is True:
            pairable = True
        device = ifaces.get("org.bluez.Device1") or {}
        if not isinstance(device, dict):
            continue
        if str(device.get("Address") or "").upper() == want and device.get("Connected") is True:
            connected = True
    if connected:
        return "connected"
    if pairable:
        return "pairing"
    return "disconnected"


async def read_link(bus, mac: str) -> str:
    intro = await bus.introspect("org.bluez", "/")
    obj = bus.get_proxy_object("org.bluez", "/", intro)
    objects = plain(await obj.get_interface("org.freedesktop.DBus.ObjectManager").call_get_managed_objects())
    return link_from_objects(objects, mac)


async def _one_player(bus, name: str) -> dict:
    path = "/org/mpris/MediaPlayer2"
    intro = await bus.introspect(name, path)
    obj = bus.get_proxy_object(name, path, intro)
    props = obj.get_interface("org.freedesktop.DBus.Properties")
    status = plain(await props.call_get("org.mpris.MediaPlayer2.Player", "PlaybackStatus"))
    meta = plain(await props.call_get("org.mpris.MediaPlayer2.Player", "Metadata")) or {}
    try:
        position = plain(await props.call_get("org.mpris.MediaPlayer2.Player", "Position"))
    except Exception:
        position = None
    if not isinstance(meta, dict):
        meta = {}
    return {
        "status": status,
        "title": meta.get("xesam:title"),
        "artist": meta.get("xesam:artist"),
        "album": meta.get("xesam:album"),
        "position_us": position,
        "length_us": meta.get("mpris:length"),
    }


async def read_players(bus, seen: dict) -> list[dict]:
    intro = await bus.introspect("org.freedesktop.DBus", "/org/freedesktop/DBus")
    obj = bus.get_proxy_object("org.freedesktop.DBus", "/org/freedesktop/DBus", intro)
    names = await obj.get_interface("org.freedesktop.DBus").call_list_names()
    found = []
    now = time.monotonic()
    for name in names:
        if not str(name).startswith("org.mpris.MediaPlayer2."):
            continue
        try:
            player = await _one_player(bus, str(name))
        except Exception:
            continue
        signature = (
            player.get("status"),
            player.get("title"),
            str(player.get("artist")),
            player.get("album"),
        )
        if seen.get(name) is None or seen.get((name, "sig")) != signature:
            seen[name] = now
            seen[(name, "sig")] = signature
        player["name"] = str(name)
        player["seen"] = seen[name]
        found.append(player)
    return found


def _dbus_thread(bus_type, failed, cache: "Snapshot", read) -> None:
    async def runner() -> None:
        poke = None
        while True:
            bus = None
            try:
                bus = MessageBus(bus_type=bus_type)
                await bus.connect()
                poke = asyncio.Event()

                def on_message(msg, poke=poke):
                    if msg.message_type == MessageType.SIGNAL and msg.member == "PropertiesChanged":
                        poke.set()
                    return None

                if await _add_match(bus):
                    bus.add_message_handler(on_message)
                while True:
                    poke.clear()
                    cache.set(await read(bus))
                    await asyncio.sleep(MIN_READ_GAP_S)
                    try:
                        await asyncio.wait_for(poke.wait(), timeout=POLL_S - MIN_READ_GAP_S)
                    except TimeoutError:
                        pass
            except Exception:
                cache.set(failed)
                await asyncio.sleep(POLL_S)
            finally:
                if bus is not None:
                    try:
                        bus.disconnect()
                    except Exception:
                        pass

    asyncio.run(runner())


class Snapshot:
    def __init__(self, value, wake: threading.Event):
        self._value = value
        self._lock = threading.Lock()
        self.wake = wake

    def set(self, value) -> None:
        with self._lock:
            same = value == self._value
            self._value = value
        if not same:
            self.wake.set()

    def get(self):
        with self._lock:
            return self._value


class BluezLink:
    """Receiver Connected, over the system bus. No unit test."""

    def __init__(self, mac: str, wake: threading.Event):
        self.mac = mac
        self.cache = Snapshot("unknown", wake)

    def read(self) -> str:
        return self.cache.get()

    def start(self) -> None:
        threading.Thread(
            target=_dbus_thread,
            args=(BusType.SYSTEM, "unknown", self.cache, lambda bus: read_link(bus, self.mac)),
            name="desk-bluez",
            daemon=True,
        ).start()


class MprisPlayers:
    """Session-bus players. No unit test."""

    def __init__(self, wake: threading.Event):
        self.cache = Snapshot([], wake)
        self._seen: dict = {}

    def read(self) -> list[dict]:
        return list(self.cache.get())

    def start(self) -> None:
        threading.Thread(
            target=_dbus_thread,
            args=(BusType.SESSION, [], self.cache, lambda bus: read_players(bus, self._seen)),
            name="desk-mpris",
            daemon=True,
        ).start()


async def read_once(mac: str) -> tuple[str, list[dict]]:
    link = "unknown"
    players: list[dict] = []
    try:
        bus = MessageBus(bus_type=BusType.SYSTEM)
        await bus.connect()
        try:
            link = await read_link(bus, mac)
        finally:
            bus.disconnect()
    except Exception:
        link = "unknown"
    try:
        bus = MessageBus(bus_type=BusType.SESSION)
        await bus.connect()
        try:
            players = await read_players(bus, {})
        finally:
            bus.disconnect()
    except Exception:
        players = []
    return link, players


def render_once(link, players, out) -> None:
    status = build_status(0, link.read(), choose_player(players.read()))
    out.write(encode(status).decode("ascii") + "\n")


def log_stderr(message: str) -> None:
    print(message, file=sys.stderr, flush=True)


def cmd_init(args) -> int:
    try:
        init_desk(desk_root(), args.device, args.mac, args.force)
    except ValueError as exc:
        print(exc, file=sys.stderr)
        return 1
    return 0


def cmd_once(_args) -> int:
    try:
        cfg = load_config(desk_root())
    except ValueError as exc:
        print(exc, file=sys.stderr)
        return 1
    link_state, players = asyncio.run(read_once(str(cfg["receiver_mac"])))
    render_once(MemoryLink(link_state), MemoryPlayers(players), sys.stdout)
    return 0


def cmd_run(_args) -> int:
    try:
        cfg = load_config(desk_root())
    except ValueError as exc:
        print(exc, file=sys.stderr)
        return 1
    wake = threading.Event()
    link = BluezLink(str(cfg["receiver_mac"]), wake)
    players = MprisPlayers(wake)
    link.start()
    players.start()
    client = DeviceClient(str(cfg["device"]), int(cfg["port"]), str(cfg["token"]))
    run_loop(link, players, client, WallClock(wake), log_stderr)
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="desk_status.py")
    sub = parser.add_subparsers(dest="cmd", required=True)
    init = sub.add_parser("init", help="write the desk config and token")
    init.add_argument("--device", required=True)
    init.add_argument("--mac", required=True)
    init.add_argument("--force", action="store_true")
    init.set_defaults(func=cmd_init)
    once = sub.add_parser("once", help="print one status snapshot and send nothing")
    once.set_defaults(func=cmd_once)
    run = sub.add_parser("run", help="push status until stopped")
    run.set_defaults(func=cmd_run)
    args = parser.parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
