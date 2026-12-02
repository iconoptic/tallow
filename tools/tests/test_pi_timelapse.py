"""Printer Pi USB timelapse: print-state steps, snapshot URL, encode, retention."""

from __future__ import annotations

import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MODULE = ROOT / "printer" / "pi" / "timelapse.py"
SHELL = ROOT / "printer" / "pi" / "timelapse.sh"


def load():
    spec = importlib.util.spec_from_file_location("tallow_timelapse", MODULE)
    if spec is None or spec.loader is None:
        raise RuntimeError(f"cannot load {MODULE}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


tl = load()
WHEN = datetime(2026, 11, 22, 8, 15, 0, tzinfo=timezone.utc)


class Steps(unittest.TestCase):
    def test_constants(self) -> None:
        self.assertEqual(tl.POLL_SECONDS, 5)
        self.assertEqual(tl.FRAME_SECONDS, 30)
        self.assertEqual(tl.OUTPUT_FPS, 30)
        self.assertEqual(tl.CRF, 23)
        self.assertEqual(tl.THREADS, 2)
        self.assertEqual(tl.CAP_BYTES, 2 * 1024 * 1024 * 1024)
        self.assertEqual(tl.SNAPSHOT_URL, "http://127.0.0.1:8080/?action=snapshot")

    def test_idle_complete_does_nothing_and_printing_starts(self) -> None:
        self.assertEqual(tl.step("idle", "complete", False), ("idle", "none"))
        self.assertEqual(tl.step("idle", "error", False), ("idle", "none"))
        self.assertEqual(tl.step("idle", "standby", False), ("idle", "none"))
        self.assertEqual(tl.step("idle", "printing", False), ("capturing", "start"))

    def test_capture_interval_and_pause_resume(self) -> None:
        self.assertEqual(tl.step("capturing", "printing", False), ("capturing", "none"))
        self.assertEqual(tl.step("capturing", "printing", True), ("capturing", "snap"))
        self.assertEqual(tl.step("capturing", "paused", True), ("paused", "pause"))
        self.assertEqual(tl.step("paused", "paused", True), ("paused", "none"))
        self.assertEqual(tl.step("paused", "printing", True), ("capturing", "resume"))
        self.assertFalse(tl.frame_due(10.0, 39.0))
        self.assertTrue(tl.frame_due(10.0, 40.0))
        self.assertTrue(tl.frame_due(0.0, 1.0))

    def test_finish_once_on_complete_cancel_or_error(self) -> None:
        for state in ("complete", "cancelled", "error"):
            self.assertEqual(tl.step("capturing", state, True), ("idle", "finish"))
            self.assertEqual(tl.step("paused", state, False), ("idle", "finish"))
            self.assertEqual(tl.step("idle", state, True), ("idle", "none"))
        self.assertEqual(tl.step("capturing", "standby", False), ("idle", "finish"))

    def test_unknown_state_does_not_finish_a_job(self) -> None:
        self.assertEqual(tl.step("capturing", "mystery", True), ("capturing", "none"))
        self.assertEqual(tl.step("paused", "mystery", False), ("paused", "none"))


class NamesAndEncode(unittest.TestCase):
    def test_filename_strips_directories(self) -> None:
        self.assertEqual(tl.sanitize_filename("../../etc/passwd"), "passwd")
        self.assertEqual(tl.sanitize_filename("my print.gcode"), "my_print.gcode")
        self.assertEqual(tl.sanitize_filename(""), "print")
        self.assertEqual(tl.sanitize_filename(".."), "print")
        self.assertEqual(tl.video_name("cube20.gcode", WHEN), "cube20.gcode-20261122T081500Z.mp4")

    def test_parse_print_stats(self) -> None:
        state, filename = tl.parse_print_stats(
            {"result": {"status": {"print_stats": {"state": "printing", "filename": "cube20.gcode"}}}}
        )
        self.assertEqual(state, "printing")
        self.assertEqual(filename, "cube20.gcode")

    def test_ffmpeg_argv(self) -> None:
        argv = tl.ffmpeg_argv(Path("/tmp/frames"), Path("/tmp/out.mp4"))
        self.assertEqual(
            argv,
            [
                "ffmpeg",
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-framerate",
                "30",
                "-start_number",
                "1",
                "-i",
                "/tmp/frames/frame%06d.jpg",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-crf",
                "23",
                "-an",
                "-threads",
                "2",
                "/tmp/out.mp4",
            ],
        )

    def test_job_directory_is_unique(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            first = tl.new_job(root, "cube20.gcode", WHEN)
            second = tl.new_job(root, "cube20.gcode", WHEN)
            self.assertNotEqual(first.frames_dir, second.frames_dir)
            self.assertTrue(first.frames_dir.is_dir())
            self.assertTrue(second.frames_dir.is_dir())
            self.assertEqual(first.video_path.name, "cube20.gcode-20261122T081500Z.mp4")
            self.assertTrue(second.video_path.name.startswith("cube20.gcode-20261122T081500Z-"))


class Retention(unittest.TestCase):
    def test_deletes_oldest_and_keeps_the_newest(self) -> None:
        items = [("a", 80, 1.0), ("b", 80, 2.0), ("c", 80, 3.0)]
        self.assertEqual(tl.choose_deletions(items, 100), ["a", "b"])
        self.assertEqual(tl.choose_deletions([("only", 500, 1.0)], 100), [])
        self.assertEqual(tl.choose_deletions([("a", 40, 1.0), ("b", 40, 2.0), ("c", 40, 3.0)], 100), ["a"])

    def test_apply_retention_leaves_frames_and_the_newest_video(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            old = root / "old.mp4"
            new = root / "new.mp4"
            old.write_bytes(b"a" * 80)
            new.write_bytes(b"b" * 80)
            os.utime(old, (1, 1))
            os.utime(new, (2, 2))
            frames = root / "jobs" / "clip"
            frames.mkdir(parents=True)
            (frames / "frame000001.jpg").write_bytes(b"x" * 1000)
            deleted = tl.apply_retention(root, cap=100)
            self.assertEqual(deleted, [old])
            self.assertFalse(old.exists())
            self.assertTrue(new.exists())
            self.assertTrue((frames / "frame000001.jpg").exists())


class UnitFile(unittest.TestCase):
    def test_self_test_unit_follows_moonraker_and_does_not_restart_klipper(self) -> None:
        script = SHELL.read_text()
        self.assertNotRegex(script, r"systemctl[^\n]*restart[^\n]*klipper")
        self.assertNotRegex(script, r"systemctl[^\n]*restart[^\n]*moonraker")
        with tempfile.TemporaryDirectory() as tmp:
            result = subprocess.run(
                ["bash", str(SHELL), "--self-test", tmp],
                cwd=ROOT,
                check=False,
                capture_output=True,
                text=True,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            text = (Path(tmp) / "tallow-timelapse.service").read_text()
        lowered = text.lower()
        self.assertNotIn("klipper", lowered)
        self.assertIn("After=moonraker.service\n", text)
        self.assertIn("ExecStart=", text)
        self.assertTrue(text.split("ExecStart=", 1)[1].splitlines()[0].endswith("/.local/lib/tallow/timelapse.py"))
        self.assertIn("Restart=on-failure", text)
        self.assertNotIn("restart moonraker", lowered)
        self.assertNotIn("restart klipper", lowered)
