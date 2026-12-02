"""Status snapshots and the push loop. No BlueZ and no MPRIS bus."""

from __future__ import annotations

import json
import os
import socket
import stat
import subprocess
import sys
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import desk_status  # noqa: E402

TOKEN = "0123456789abcdef0123456789abcdea"
MAC = "aa:bb:cc:dd:ee:ff"
PYTHON = ROOT / ".venv" / "bin" / "python"
SCRIPT = ROOT / "tools" / "desk_status.py"


class Halt(Exception):
    pass


class Clock:
    def __init__(self, stop_after: int | None = None):
        self.now = 0.0
        self.slept: list[float] = []
        self.stop_after = stop_after
        self.on_sleep = None

    def time(self) -> float:
        return self.now

    def sleep(self, seconds: float) -> None:
        self.slept.append(seconds)
        self.now += float(seconds)
        if self.on_sleep is not None:
            self.on_sleep(self)
        if self.stop_after is not None and len(self.slept) >= self.stop_after:
            raise Halt


class Handler(BaseHTTPRequestHandler):
    def do_GET(self) -> None:
        self.server.hits.append(("GET", self.path, self.headers.get("Authorization"), b""))
        body = b'{"v":1}\n'
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self) -> None:
        length = int(self.headers.get("Content-Length", "0"))
        raw = self.rfile.read(length)
        self.server.hits.append(("POST", self.path, self.headers.get("Authorization"), raw))
        if self.server.codes:
            code = self.server.codes.pop(0)
        else:
            code = 200
        body = b'{"ok":true}\n'
        self.send_response(code)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, fmt: str, *args) -> None:
        return


def serve() -> ThreadingHTTPServer:
    httpd = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    httpd.hits = []
    httpd.codes = []
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()
    return httpd


def player(**extra) -> dict:
    base = {
        "name": "org.mpris.MediaPlayer2.mpv",
        "status": "Playing",
        "title": "Teardown",
        "artist": "Some Band",
        "album": "Some Album",
        "position_us": 10_000_000,
        "length_us": 225_000_000,
        "seen": 1,
    }
    base.update(extra)
    return base


class CleanText(unittest.TestCase):
    def test_accents_become_ascii(self) -> None:
        self.assertEqual(desk_status.ascii_clean("Beyoncé"), "Beyonce")

    def test_cjk_and_emoji_become_question_marks(self) -> None:
        cleaned = desk_status.ascii_clean("東京😊")
        self.assertTrue(cleaned)
        self.assertTrue(all(ch == "?" for ch in cleaned))
        self.assertTrue(cleaned.isascii())

    def test_a_long_title_is_cut_to_96_bytes(self) -> None:
        self.assertEqual(len(desk_status.ascii_clean("x" * 400).encode("ascii")), 96)


class BuildStatus(unittest.TestCase):
    def test_an_artist_list_is_joined(self) -> None:
        status = desk_status.build_status(3, "connected", player(artist=["A", "B"]))
        self.assertEqual(status["artist"], "A, B")
        self.assertEqual(status["v"], 1)
        self.assertIsNone(status["volume_pct"])
        self.assertEqual(status["playback"], "playing")

    def test_a_missing_length_is_null(self) -> None:
        status = desk_status.build_status(1, "connected", player(status="Paused", length_us=None))
        self.assertIsNone(status["duration_s"])
        self.assertEqual(status["position_s"], 10)
        self.assertEqual(status["playback"], "paused")

    def test_a_negative_position_is_null(self) -> None:
        status = desk_status.build_status(1, "connected", player(position_us=-5))
        self.assertIsNone(status["position_s"])


class ChooseAndChange(unittest.TestCase):
    def test_playing_wins_and_the_bluez_remote_is_ignored(self) -> None:
        chosen = desk_status.choose_player(
            [
                {"name": "org.mpris.MediaPlayer2.bluez.hci0", "status": "Playing", "seen": 9},
                {"name": "org.mpris.MediaPlayer2.paused", "status": "Paused", "seen": 3},
                {"name": "org.mpris.MediaPlayer2.play", "status": "Playing", "seen": 1},
            ]
        )
        self.assertEqual(chosen["name"], "org.mpris.MediaPlayer2.play")
        recent = desk_status.choose_player(
            [
                {"name": "org.mpris.MediaPlayer2.old", "status": "Stopped", "seen": 1},
                {"name": "org.mpris.MediaPlayer2.new", "status": "Stopped", "seen": 5},
                {"name": "org.mpris.MediaPlayer2.bluez", "status": "Playing", "seen": 9},
            ]
        )
        self.assertEqual(recent["name"], "org.mpris.MediaPlayer2.new")
        self.assertIsNone(desk_status.choose_player([]))

    def test_seq_and_predicted_position_creep_are_ignored(self) -> None:
        prev = desk_status.build_status(1, "connected", player(title="A", position_us=10_000_000))
        crept = desk_status.build_status(99, "connected", player(title="A", position_us=20_000_000))
        self.assertFalse(desk_status.changed(prev, crept, 10))
        jumped = desk_status.build_status(2, "connected", player(title="A", position_us=40_000_000))
        self.assertTrue(desk_status.changed(prev, jumped, 10))
        renamed = desk_status.build_status(2, "connected", player(title="B", position_us=20_000_000))
        self.assertTrue(desk_status.changed(prev, renamed, 10))

    def test_encode_of_full_fields_stays_under_1024(self) -> None:
        status = desk_status.build_status(
            4294967295,
            "disconnected",
            player(title="T" * 400, artist="A" * 400, album="B" * 400, position_us=86399_000_000, length_us=86399_000_000),
        )
        body = desk_status.encode(status)
        self.assertLess(len(body), 1024)
        self.assertEqual(len(json.loads(body)["title"]), 96)
        huge = dict(status)
        huge["title"] = "x" * 900
        huge["artist"] = "y" * 200
        with self.assertRaises(ValueError):
            desk_status.encode(huge)


def bluez_tree(*entries) -> dict:
    """A GetManagedObjects tree. Each entry is (adapter, Connected, Pairable)."""
    tree: dict = {}
    for adapter, connected, pairable in entries:
        tree[f"/org/bluez/{adapter}"] = {"org.bluez.Adapter1": {"Pairable": pairable}}
        tree[f"/org/bluez/{adapter}/dev_AA_BB_CC_DD_EE_FF"] = {
            "org.bluez.Device1": {"Address": MAC.upper(), "Connected": connected}
        }
    return tree


class LinkReader(unittest.TestCase):
    def test_connected_on_one_adapter_is_not_hidden_by_a_stale_record_on_another(self) -> None:
        for order in ((("hci0", False, False), ("hci1", True, False)), (("hci0", True, False), ("hci1", False, False))):
            self.assertEqual(desk_status.link_from_objects(bluez_tree(*order), MAC), "connected", order)

    def test_a_pairable_adapter_reads_as_pairing_until_the_receiver_connects(self) -> None:
        self.assertEqual(desk_status.link_from_objects(bluez_tree(("hci0", False, True)), MAC), "pairing")
        self.assertEqual(desk_status.link_from_objects(bluez_tree(("hci0", True, True)), MAC), "connected")

    def test_an_unknown_receiver_reads_as_disconnected_and_junk_as_unknown(self) -> None:
        self.assertEqual(desk_status.link_from_objects(bluez_tree(("hci0", True, False)), "11:22:33:44:55:66"), "disconnected")
        self.assertEqual(desk_status.link_from_objects(None, MAC), "unknown")
        self.assertEqual(desk_status.link_from_objects({"/x": "junk"}, MAC), "disconnected")


class GarbledReply(unittest.TestCase):
    def test_a_reply_that_is_not_http_is_a_connection_error_the_loop_can_back_off_on(self) -> None:
        listener = socket.socket()
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)

        def answer() -> None:
            conn, _ = listener.accept()
            conn.recv(4096)
            conn.sendall(b"not http at all\r\n\r\n")
            conn.close()

        threading.Thread(target=answer, daemon=True).start()
        try:
            client = desk_status.DeviceClient("127.0.0.1", listener.getsockname()[1], TOKEN)
            with self.assertRaises(OSError):
                client.post(b"{}")
        finally:
            listener.close()


class PushLoop(unittest.TestCase):
    def test_a_change_is_pushed_and_a_repeat_is_not(self) -> None:
        httpd = serve()
        try:
            port = httpd.server_address[1]
            client = desk_status.DeviceClient("127.0.0.1", port, TOKEN)
            players = desk_status.MemoryPlayers([player(title="A", status="Stopped")])
            clock = Clock()

            def retitle(now: Clock) -> None:
                if now.now == 2:
                    players.players[0]["title"] = "B"

            clock.on_sleep = retitle
            desk_status.run_loop(desk_status.MemoryLink("connected"), players, client, clock, lambda _m: None, cycles=2)
            posts = [hit for hit in httpd.hits if hit[0] == "POST"]
            self.assertEqual(len(posts), 2)
            self.assertIn(b'"title":"A"', posts[0][3])
            self.assertIn(b'"title":"B"', posts[1][3])
            desk_status.run_loop(desk_status.MemoryLink("connected"), players, client, Clock(), lambda _m: None, cycles=3)
            posts = [hit for hit in httpd.hits if hit[0] == "POST"]
            self.assertEqual(len(posts), 3)
        finally:
            httpd.shutdown()
            httpd.server_close()

    def test_a_heartbeat_lands_at_15_seconds(self) -> None:
        httpd = serve()
        try:
            port = httpd.server_address[1]
            client = desk_status.DeviceClient("127.0.0.1", port, TOKEN)
            clock = Clock()
            times: list[float] = []
            real_post = client.post

            def post(body: bytes) -> int:
                times.append(clock.time())
                return real_post(body)

            client.post = post
            desk_status.run_loop(
                desk_status.MemoryLink("disconnected"),
                desk_status.MemoryPlayers([player(status="Stopped")]),
                client,
                clock,
                lambda _m: None,
                cycles=9,
            )
            self.assertEqual(times, [0.0, 15.0])
        finally:
            httpd.shutdown()
            httpd.server_close()

    def test_a_401_stops_and_is_logged_once(self) -> None:
        httpd = serve()
        httpd.codes = [401, 401, 401]
        logs: list[str] = []
        try:
            client = desk_status.DeviceClient("127.0.0.1", httpd.server_address[1], TOKEN)
            desk_status.run_loop(
                desk_status.MemoryLink("connected"),
                desk_status.MemoryPlayers([player()]),
                client,
                Clock(),
                logs.append,
                cycles=4,
            )
            posts = [hit for hit in httpd.hits if hit[0] == "POST"]
            self.assertEqual(len(posts), 1)
            self.assertEqual(logs, ["401 stopped"])
        finally:
            httpd.shutdown()
            httpd.server_close()

    def test_a_refused_connection_backs_off(self) -> None:
        sock = socket.socket()
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
        sock.close()
        client = desk_status.DeviceClient("127.0.0.1", port, TOKEN, timeout=0.2)
        clock = Clock(stop_after=6)
        logs: list[str] = []
        try:
            desk_status.run_loop(
                desk_status.MemoryLink("connected"),
                desk_status.MemoryPlayers([player()]),
                client,
                clock,
                logs.append,
            )
        except Halt:
            pass
        self.assertEqual(clock.slept, [1, 2, 4, 8, 15, 15])
        self.assertTrue(logs)
        self.assertNotIn(TOKEN, "\n".join(logs))

    def test_a_400_is_logged_and_the_loop_continues(self) -> None:
        httpd = serve()
        httpd.codes = [400]
        logs: list[str] = []
        try:
            players = desk_status.MemoryPlayers([player(title="A", status="Stopped")])
            clock = Clock()

            def retitle(now: Clock) -> None:
                if now.now >= 2:
                    players.players[0]["title"] = "B"

            clock.on_sleep = retitle
            client = desk_status.DeviceClient("127.0.0.1", httpd.server_address[1], TOKEN)
            desk_status.run_loop(desk_status.MemoryLink("connected"), players, client, clock, logs.append, cycles=2)
            posts = [hit for hit in httpd.hits if hit[0] == "POST"]
            self.assertEqual(len(posts), 2)
            self.assertEqual(logs, ["status 400"])
            self.assertNotIn("401", "\n".join(logs))
        finally:
            httpd.shutdown()
            httpd.server_close()

    def test_health_answers_before_a_refused_post_is_retried(self) -> None:
        class Scripted:
            def __init__(self) -> None:
                self.events: list[str] = []

            def post(self, _body: bytes) -> int:
                self.events.append("post")
                if self.events.count("post") == 1:
                    raise ConnectionRefusedError
                return 200

            def health(self) -> int:
                self.events.append("health")
                if self.events.count("health") == 1:
                    raise ConnectionRefusedError
                return 200

        client = Scripted()
        clock = Clock(stop_after=4)
        try:
            desk_status.run_loop(
                desk_status.MemoryLink("connected"),
                desk_status.MemoryPlayers([player(status="Stopped")]),
                client,
                clock,
                lambda _m: None,
            )
        except Halt:
            pass
        self.assertEqual(client.events[:4], ["post", "health", "health", "post"])

    def test_the_token_is_absent_from_logs_and_once_output(self) -> None:
        httpd = serve()
        logs: list[str] = []
        try:
            client = desk_status.DeviceClient("127.0.0.1", httpd.server_address[1], TOKEN)
            desk_status.run_loop(
                desk_status.MemoryLink("connected"),
                desk_status.MemoryPlayers([player(status="Stopped")]),
                client,
                Clock(),
                logs.append,
                cycles=1,
            )
            posts = [hit for hit in httpd.hits if hit[0] == "POST"]
            self.assertEqual(posts[0][2], f"Bearer {TOKEN}")
            health = [hit for hit in httpd.hits if hit[0] == "GET"]
            self.assertEqual(health, [])
            self.assertNotIn(TOKEN, "\n".join(logs))
            import io

            buf = io.StringIO()
            desk_status.render_once(
                desk_status.MemoryLink("connected"),
                desk_status.MemoryPlayers([player()]),
                buf,
            )
            self.assertNotIn(TOKEN, buf.getvalue())
            self.assertIn('"title":"Teardown"', buf.getvalue())
        finally:
            httpd.shutdown()
            httpd.server_close()


class InitFiles(unittest.TestCase):
    def test_init_writes_both_files_and_keeps_the_other_secret_lines(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            secrets_path = root / "firmware" / "desk" / "secrets.yaml"
            secrets_path.parent.mkdir(parents=True)
            secrets_path.write_text("wifi_ssid: tallow-iot\ndesk_token: " + "0" * 32 + "\nwifi_password: keep-me\n# note\n")
            secrets_path.chmod(0o644)
            env = os.environ.copy()
            env["TALLOW_DESK_ROOT"] = str(root)
            result = subprocess.run(
                [str(PYTHON), str(SCRIPT), "init", "--device", "10.87.0.49", "--mac", "AA:BB:CC:DD:EE:FF"],
                cwd=ROOT,
                check=False,
                capture_output=True,
                text=True,
                env=env,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            config = root / "data" / "desk" / "config.json"
            self.assertEqual(stat.S_IMODE(config.stat().st_mode), 0o600)
            self.assertEqual(stat.S_IMODE(config.parent.stat().st_mode), 0o700)
            self.assertEqual(stat.S_IMODE(secrets_path.stat().st_mode), 0o600)
            data = json.loads(config.read_text())
            token = data["token"]
            self.assertEqual(len(token), 32)
            self.assertNotIn(token, result.stdout)
            self.assertNotIn(token, result.stderr)
            self.assertEqual(data["device"], "10.87.0.49")
            self.assertEqual(data["port"], 8090)
            self.assertEqual(data["receiver_mac"], MAC)
            text = secrets_path.read_text()
            self.assertIn("wifi_ssid: tallow-iot\n", text)
            self.assertIn("wifi_password: keep-me\n", text)
            self.assertIn("# note\n", text)
            self.assertIn(f"desk_token: {token}\n", text)
            self.assertNotIn("desk_token: " + "0" * 32, text)
            again = subprocess.run(
                [str(PYTHON), str(SCRIPT), "init", "--device", "10.87.0.49", "--mac", MAC],
                cwd=ROOT,
                check=False,
                capture_output=True,
                text=True,
                env=env,
            )
            self.assertNotEqual(again.returncode, 0)
            self.assertEqual(config.read_text(), json.dumps(data, indent=2) + "\n")
            self.assertNotIn(token, again.stdout)
            self.assertNotIn(token, again.stderr)

    def test_an_address_off_the_subnet_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            env = os.environ.copy()
            env["TALLOW_DESK_ROOT"] = str(root)
            result = subprocess.run(
                [str(PYTHON), str(SCRIPT), "init", "--device", "192.168.1.5", "--mac", MAC],
                cwd=ROOT,
                check=False,
                capture_output=True,
                text=True,
                env=env,
            )
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("10.87.0.0/24", result.stderr)
            self.assertFalse((root / "data" / "desk" / "config.json").exists())
            self.assertFalse((root / "firmware" / "desk" / "secrets.yaml").exists())

    def test_once_help_exits_clean(self) -> None:
        result = subprocess.run(
            [str(PYTHON), str(SCRIPT), "once", "--help"],
            cwd=ROOT,
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
