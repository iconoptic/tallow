"""tools/agent_stats.py: the den side keeps ssh's last stderr line. A fake ssh is put on PATH."""

from __future__ import annotations

import os
import stat
import sys
import tempfile
import time
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))

import agent_stats  # noqa: E402


def fake_ssh(directory: Path, body: str) -> None:
    path = directory / "ssh"
    path.write_text("#!/bin/sh\n" + body)
    path.chmod(path.stat().st_mode | stat.S_IXUSR)


class DenStderr(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.old_path = os.environ["PATH"]
        self.addCleanup(os.environ.__setitem__, "PATH", self.old_path)
        os.environ["PATH"] = self.tmp.name + os.pathsep + self.old_path

    def wait_for(self, den: agent_stats.Den, want) -> None:
        deadline = time.time() + 5
        while time.time() < deadline and not want(den):
            time.sleep(0.02)
        self.assertTrue(want(den), (den.state, den.err))

    def test_the_last_nonempty_stderr_line_is_shown_when_the_den_is_down(self) -> None:
        fake_ssh(Path(self.tmp.name),
                 'cat >/dev/null\necho "Warning: first" >&2\n'
                 'echo "ssh: connect to host 192.168.86.41 port 22: Connection timed out" >&2\n'
                 'echo >&2\nexit 255\n')
        den = agent_stats.Den()
        self.wait_for(den, lambda d: d.state == "reconnecting" and "timed out" in d.err)
        self.assertEqual(den.err, "ssh: connect to host 192.168.86.41 port 22: Connection timed out")
        self.assertEqual(den.status(200),
                         "den reconnecting: ssh: connect to host 192.168.86.41 port 22: Connection timed out")

    def test_the_status_is_cut_to_the_pane_width(self) -> None:
        den = agent_stats.Den.__new__(agent_stats.Den)
        den.sample, den.state, den.err = None, "reconnecting", "x" * 100
        self.assertEqual(len(den.status(30)), 30)
        self.assertEqual(den.status(0), "")

    def test_without_an_error_the_waiting_text_stays(self) -> None:
        den = agent_stats.Den.__new__(agent_stats.Den)
        den.sample, den.state, den.err = None, "live", ""
        self.assertEqual(den.status(80), "waiting for the first sample…")
        den.state = "reconnecting"
        self.assertEqual(den.status(80), "den reconnecting")


class Annex(unittest.TestCase):
    def test_the_laptop_preset_reads_the_sample_file_and_skips_the_rest(self) -> None:
        args = agent_stats.parse(["--laptop"])
        self.assertTrue(args.no_den and args.no_host)
        self.assertEqual(args.annex_file, agent_stats.ANNEX_FILE)

    def test_the_panel_default_uses_no_preset(self) -> None:
        args = agent_stats.parse([])
        self.assertFalse(args.no_den or args.no_host or args.no_annex or args.annex_file)

    def test_an_unset_annex_gives_no_ssh_command(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            old = agent_stats.ANNEX_DIR
            agent_stats.ANNEX_DIR = tmp
            try:
                self.assertIsNone(agent_stats.annex_argv())
                for name in ("target", "id_ed25519", "known_hosts"):
                    Path(tmp, name).write_text("monitor@192.0.2.1\n" if name == "target" else "x")
                argv = agent_stats.annex_argv()
            finally:
                agent_stats.ANNEX_DIR = old
        self.assertEqual(argv[-1], "monitor@192.0.2.1")
        self.assertIn("IdentitiesOnly=yes", argv)
        self.assertIn("StrictHostKeyChecking=yes", argv)

    def test_the_file_feed_goes_live_then_stale(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp, "sample.json")
            feed = agent_stats.FileFeed(str(path))
            time.sleep(0.2)
            self.assertEqual(feed.state, "waiting")
            self.assertTrue(feed.status(80).startswith("annex waiting"))
            path.write_text('{"cpu": [1.0]}')
            deadline = time.time() + 5
            while time.time() < deadline and feed.state != "live":
                time.sleep(0.05)
            self.assertEqual(feed.state, "live")
            self.assertEqual(feed.sample, {"cpu": [1.0]})
            self.assertTrue(agent_stats.fresh(feed))
            os.utime(path, (time.time() - 60, time.time() - 60))
            time.sleep(1.3)
            self.assertFalse(agent_stats.fresh(feed))

    def annex_ns(self, logdir: str) -> dict:
        """The sampler's functions, without its endless loop, reading logs from logdir."""
        ns: dict = {}
        exec(compile(agent_stats.SAMPLER_ANNEX.split("\ns = Sampler(")[0], "annex", "exec"), ns)
        ns["LOGDIR"] = logdir
        return ns

    def test_the_annex_sampler_compiles_and_watches_the_annex_services(self) -> None:
        compile(agent_stats.SAMPLER_ANNEX, "annex", "exec")
        self.assertIn("ANNEX_KEY = 'annex-'", agent_stats.SAMPLER_ANNEX)
        self.assertEqual(agent_stats.ANNEX_SERVICES, ("llm", "aux", "sdr"))
        own = agent_stats.SAMPLER_ANNEX.split("\nimport re\n", 1)[1]  # past the shared library
        for banned in ("podman", "api-key", "socket", "subprocess", "urllib", "connect("):
            self.assertNotIn(banned, own)

    def test_the_log_gives_context_depth_and_busy_per_router_child(self) -> None:
        log = "\n".join([
            "[ 5001] slot launch_slot_: id  0 | task 3 | processing task, is_child = 0",
            "[ 5001] slot update_slots: id  0 | task 3 | new prompt, n_ctx_slot = 65536, n_keep = 0, task.n_tokens = 1200",
            "[ 5001] slot      release: id  0 | task 3 | stop processing: n_tokens = 1500, truncated = 0",
            "[ 5001] slot launch_slot_: id  0 | task 9 | processing task, is_child = 0",
            "[ 5002] slot      release: id  0 | task 1 | stop processing: n_tokens = 77, truncated = 0",
            "[ 5002] srv  update_slots: all slots are idle",
            "not a slot line with n_tokens = 5",
            "",
        ])
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, "llm.log").write_text(log)
            ns = self.annex_ns(tmp)
            got = ns["log_state"]("llm")
            self.assertEqual(ns["log_state"]("missing"), {})
        self.assertEqual(got["5001"], {"n": 1500, "ctx": 65536, "busy": True})
        self.assertEqual(got["5002"], {"n": 77, "ctx": None, "busy": False})

    def test_a_model_is_named_from_its_argv_and_the_router_has_none(self) -> None:
        ns = self.annex_ns("/nonexistent")
        argv = ["llama-server", "--port", "5001", "--model", "/models/Ornith-1.0-9B-Q4_K_M.gguf", "--ctx-size=65536"]
        self.assertEqual(ns["arg"](argv, "--port"), "5001")
        self.assertEqual(ns["arg"](argv, "--ctx-size", "-c"), "65536")
        self.assertEqual(ns["arg"](argv, "--alias", "-a"), None)

    def test_the_annex_block_draws_services_models_and_a_dead_service(self) -> None:
        import curses

        class Scr:
            def __init__(self) -> None:
                self.rows: dict[int, str] = {}

            def getmaxyx(self):
                return 60, 100

            def erase(self): pass
            def noutrefresh(self): pass

            def addstr(self, y, x, text, attr=0):
                self.rows[y] = self.rows.get(y, "").ljust(x) + text

        class Feed:
            at = time.time()
            state = "live"
            sample = {"cpu": [10.0, 90.0], "load": 1.5, "mem": {"total": 16000, "avail": 4000},
                      "hw": {"pkg": [60.0]}, "batt": {"pct": 12, "status": "Discharging", "watts": -8.0},
                      "gpu": [{"name": "Vega", "busy": 40, "vram_used": 100, "vram_total": 512,
                               "gtt_used": 3000, "gtt_total": 7800}],
                      "annex": [{"name": "llm", "active": True, "cpu": 55.0, "mem": 6000, "mem_max": 11264,
                                 "models": [{"name": "ornith-9b", "ctx": 65536, "n": 1500, "busy": True}]},
                                {"name": "aux", "active": False, "models": []},
                                {"name": "sdr", "active": True, "cpu": 1.0, "mem": 90, "mem_max": 1024,
                                 "models": [], "dongle": False}],
                      "procs": []}

        scr = Scr()
        old = curses.color_pair
        curses.color_pair = lambda n: 0
        try:
            agent_stats.draw(scr, None, None, Feed())
        finally:
            curses.color_pair = old
        text = "\n".join(scr.rows.values())
        for want in ("ANNEX", "ornith-9b", "working", "1500/65536", "DOWN", "unplugged", "gtt", "batt"):
            self.assertIn(want, text)

    def test_live_ctx_drops_bad_rows_and_caps_at_the_window(self) -> None:
        rows = [{"used": 50, "total": 10, "label": "a"}, {"used": "x", "total": 1}, {"used": 0, "total": 5}, 7]
        self.assertEqual(agent_stats.live_ctx({"rows": rows}), [(10, 10, "a")])

    def test_an_annex_stream_sends_no_script_over_ssh(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            fake_ssh(Path(tmp), 'if [ -t 0 ]; then :; fi\ncat >/dev/null\necho \'{"cpu": [2.0]}\'\nsleep 5\n')
            old = os.environ["PATH"]
            os.environ["PATH"] = tmp + os.pathsep + old
            try:
                feed = agent_stats.Den(["ssh", "x"], script=None, name="annex")
                deadline = time.time() + 5
                while time.time() < deadline and not feed.sample:
                    time.sleep(0.05)
            finally:
                os.environ["PATH"] = old
        self.assertEqual(feed.sample, {"cpu": [2.0]})
        self.assertEqual(feed.status(80), "annex reconnecting" if feed.state == "reconnecting" else "waiting for the first sample…")


if __name__ == "__main__":
    unittest.main()
