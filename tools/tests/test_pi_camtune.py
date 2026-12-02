"""Printer Pi USB camera sharpening: ffmpeg argv, JPEG split, stream headers."""

from __future__ import annotations

import importlib.util
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MODULE = ROOT / "printer" / "pi" / "camtune.py"
SHELL = ROOT / "printer" / "pi" / "camtune.sh"
CROWSNEST = ROOT / "printer" / "pi" / "crowsnest.conf"


def load():
    spec = importlib.util.spec_from_file_location("tallow_camtune", MODULE)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load {MODULE}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


ct = load()

SAMPLE = """\
[crowsnest]
log_level: verbose

[cam 1]
mode: ustreamer
port: 8080
device: /dev/v4l/by-id/usb-046d_081b_90E4F8A0-video-index0
resolution: 1280x720
max_fps: 10
#custom_flags:

[cam 2]
port: 8081
"""


class FilterAndFrames(unittest.TestCase):
    def test_ffmpeg_argv_sharpens_the_c310_once(self) -> None:
        self.assertEqual(
            ct.ffmpeg_argv(),
            [
                "ffmpeg",
                "-hide_banner",
                "-loglevel",
                "error",
                "-nostdin",
                "-f",
                "v4l2",
                "-input_format",
                "mjpeg",
                "-framerate",
                "10",
                "-video_size",
                "1280x720",
                "-i",
                "/dev/v4l/by-id/usb-046d_081b_90E4F8A0-video-index0",
                "-vf",
                "unsharp=5:5:0.8:5:5:0.0,eq=contrast=1.12:saturation=1.06",
                "-threads",
                "1",
                "-r",
                "10",
                "-c:v",
                "mjpeg",
                "-q:v",
                "5",
                "-f",
                "image2pipe",
                "pipe:1",
            ],
        )

    def test_splitter_joins_partial_reads_and_ignores_stuffed_ff(self) -> None:
        splitter = ct.JpegSplitter()
        first = b"junk\xff\xd8\xff\x00\xd9"
        second = b"\xff\xd9\xff\xd8ok\xff\xd9"
        self.assertEqual(splitter.feed(first), [])
        self.assertEqual(splitter.feed(second), [b"\xff\xd8\xff\x00\xd9\xff\xd9", b"\xff\xd8ok\xff\xd9"])
        self.assertEqual(splitter.feed(b""), [])

    def test_splitter_drops_a_frame_past_the_limit_and_keeps_the_next(self) -> None:
        splitter = ct.JpegSplitter(limit=8)
        huge = b"\xff\xd8" + (b"\x00" * 20) + b"\xff\xd9"
        small = b"\xff\xd8\xff\xd9"
        self.assertEqual(splitter.feed(huge + small), [small])

    def test_stream_part_carries_content_length(self) -> None:
        frame = b"\xff\xd8\xff\xd9"
        part = ct.stream_part(frame)
        self.assertTrue(part.startswith(b"--frame\r\nContent-Type: image/jpeg\r\nContent-Length: 4\r\n\r\n"))
        self.assertTrue(part.endswith(frame + b"\r\n"))
        head = ct.stream_response_head()
        self.assertIn(b"HTTP/1.0 200 OK\r\n", head)
        self.assertIn(b"multipart/x-mixed-replace; boundary=frame", head)

    def test_action_is_the_ustreamer_query(self) -> None:
        self.assertEqual(ct.action_of(b"GET /?action=stream HTTP/1.0\r\nHost: 127.0.0.1\r\n"), "stream")
        self.assertEqual(ct.action_of(b"GET /?action=snapshot HTTP/1.1\r\n\r\n"), "snapshot")
        self.assertIsNone(ct.action_of(b"GET /webcam/?action=stream HTTP/1.0\r\n"))
        self.assertIsNone(ct.action_of(b"POST /?action=stream HTTP/1.0\r\n"))

    def test_hub_returns_the_newest_frame(self) -> None:
        hub = ct.Hub()
        hub.publish(b"\xff\xd8a\xff\xd9")
        hub.publish(b"\xff\xd8b\xff\xd9")
        got = hub.wait_next(0, 0.01)
        self.assertIsNotNone(got)
        assert got is not None
        self.assertEqual(got, (2, b"\xff\xd8b\xff\xd9"))
        self.assertIsNone(hub.wait_next(got[0], 0.01))


class Crowsnest(unittest.TestCase):
    def test_cam_1_is_commented_and_a_later_cam_is_not(self) -> None:
        once = ct.comment_cam_section(SAMPLE)
        self.assertEqual(ct.comment_cam_section(once), once)
        self.assertIn(ct.NOTE.strip(), once)
        self.assertNotIn("\n[cam 1]\n", once)
        self.assertIn("\n# [cam 1]\n", once)
        self.assertIn("\n# mode: ustreamer\n", once)
        self.assertIn("\n[cam 2]\n", once)
        self.assertIn("\nport: 8081\n", once)
        self.assertTrue(once.startswith("[crowsnest]\n"))
        self.assertIn("\n#custom_flags:\n", once)

    def test_repo_crowsnest_is_already_retired(self) -> None:
        text = CROWSNEST.read_text()
        self.assertEqual(ct.comment_cam_section(text), text)
        self.assertNotRegex(text, r"(?m)^\[cam 1\]$")
        self.assertIn(ct.NOTE.strip(), text)

    def test_comment_file_keeps_the_mode_and_is_idempotent(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "crowsnest.conf"
            path.write_text(SAMPLE)
            path.chmod(0o640)
            ct.comment_crowsnest_file(path)
            written = path.read_text()
            self.assertEqual(written, ct.comment_cam_section(SAMPLE))
            self.assertEqual(path.stat().st_mode & 0o777, 0o640)
            ct.comment_crowsnest_file(path)
            self.assertEqual(path.read_text(), written)


class UnitFile(unittest.TestCase):
    def test_self_test_unit_caps_cpu_and_does_not_restart_klipper(self) -> None:
        script = SHELL.read_text()
        self.assertIn("sudo systemctl restart crowsnest\n", script)
        self.assertNotRegex(script, r"systemctl[^\n]*restart[^\n]*(klipper|moonraker|nginx)")
        with tempfile.TemporaryDirectory() as tmp:
            result = subprocess.run(
                ["bash", str(SHELL), "--self-test", tmp],
                cwd=ROOT,
                check=False,
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            text = (Path(tmp) / "tallow-camtune.service").read_text()
        self.assertIn("After=crowsnest.service\n", text)
        self.assertIn("Nice=10\n", text)
        self.assertIn("CPUQuota=80%\n", text)
        self.assertTrue(text.split("ExecStart=", 1)[1].splitlines()[0].endswith("/.local/lib/tallow/camtune.py"))
        self.assertIn("Restart=on-failure", text)
        lowered = text.lower()
        self.assertNotIn("klipper", lowered)
        self.assertNotIn("moonraker", lowered)
        self.assertNotIn("nginx", lowered)
