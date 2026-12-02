"""Dry-run plans for the desk audio script and the bridge installer."""

from __future__ import annotations

import os
import re
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
AUDIO = ROOT / "tools" / "setup_desk_audio.sh"
INSTALL = ROOT / "tools" / "install_desk_bridge.sh"
MAC = "aa:bb:cc:dd:ee:ff"
MAC_RE = re.compile(r"(?:[0-9a-f]{2}:){5}[0-9a-f]{2}")
STUBS = ("bluetoothctl", "wpctl", "rfkill", "busctl", "systemctl", "mkdir", "cp", "rm")


def run(script: Path, args: list[str]) -> tuple[int, str, str, str]:
    with tempfile.TemporaryDirectory() as tmp:
        bindir = Path(tmp)
        mark = bindir / "called"
        for name in STUBS:
            path = bindir / name
            path.write_text(
                "#!/bin/sh\n"
                f"printf '%s\\n' \"{name} $*\" >> {mark}\n"
                "exit 99\n"
            )
            path.chmod(0o755)
        env = os.environ.copy()
        env["PATH"] = f"{bindir}{os.pathsep}{env['PATH']}"
        result = subprocess.run(
            ["bash", str(script), *args],
            cwd=ROOT,
            check=False,
            capture_output=True,
            text=True,
            env=env,
        )
        called = mark.read_text() if mark.exists() else ""
        return result.returncode, result.stdout, result.stderr, called


class DeskAudioPlan(unittest.TestCase):
    def test_a_bad_mac_is_refused(self) -> None:
        for bad in ("not-a-mac", "aa:bb:cc:dd:ee", "gg:bb:cc:dd:ee:ff", "aabbccddeeff"):
            code, out, err, called = run(AUDIO, ["--dry-run", "pair", bad])
            self.assertNotEqual(code, 0, bad)
            self.assertIn("MAC", err)
            self.assertNotIn("bluetoothctl", out)
            self.assertEqual(called, "")

    def test_pair_names_one_mac_and_stops_the_scan(self) -> None:
        code, out, err, called = run(AUDIO, ["--dry-run", "pair", MAC])
        self.assertEqual(code, 0, err)
        self.assertEqual(called, "")
        self.assertEqual(MAC_RE.findall(out), [MAC, MAC, MAC])
        self.assertEqual(set(MAC_RE.findall(out)), {MAC})
        lines = [line for line in out.splitlines() if line.strip()]
        self.assertIn("scan on", lines)
        self.assertIn("scan off", lines)
        self.assertLess(lines.index("scan on"), lines.index("scan off"))
        self.assertTrue(lines[-1].endswith("pairable off"))
        self.assertNotIn("0bda:d723", out)
        self.assertNotIn("0bda:d723", err)
        self.assertNotIn("rfkill", out)

    def test_forget_names_one_mac(self) -> None:
        code, out, err, called = run(AUDIO, ["forget", "--dry-run", MAC.upper()])
        self.assertEqual(code, 0, err)
        self.assertEqual(called, "")
        self.assertEqual(MAC_RE.findall(out), [MAC])
        self.assertIn("remove", out)
        self.assertTrue(out.strip().splitlines()[-1].endswith("pairable off"))
        self.assertNotIn("0bda:d723", out + err)

    def test_adapter_override_is_only_for_status(self) -> None:
        code, _out, err, called = run(AUDIO, ["--dry-run", "--adapter", "hci0", "pair", MAC])
        self.assertNotEqual(code, 0)
        self.assertIn("--adapter", err)
        self.assertEqual(called, "")
        code, out, err, called = run(AUDIO, ["status", "--dry-run"])
        self.assertEqual(code, 0, err)
        self.assertIn("read-only", out)
        self.assertNotIn("0bda:d723", out + err)
        self.assertEqual(called, "")

    def test_help_exits_clean(self) -> None:
        code, out, err, called = run(AUDIO, ["--help"])
        self.assertEqual(code, 0, err)
        self.assertIn("pair", out)
        self.assertIn("--dry-run", out)
        self.assertEqual(called, "")


def step(reply: str, ok: str, bad: str, seconds: int = 1, old: str = "") -> tuple[int, str]:
    """Run bt_step with a canned bluetoothctl log. ``reply`` is what bluetoothctl answers."""
    with tempfile.TemporaryDirectory() as tmp:
        log = Path(tmp) / "log"
        log.write_text(old)
        script = (
            f'source "{AUDIO}"; LIVE_LOG="{log}"; '
            f"bt_send() {{ printf '%s' {reply!r} >>\"$LIVE_LOG\"; }}; "
            f"bt_step 'pair {MAC}' '{ok}' '{bad}' {seconds}"
        )
        result = subprocess.run(["bash", "-c", script], check=False, capture_output=True, text=True)
        return result.returncode, result.stderr


class DeskAudioSteps(unittest.TestCase):
    def test_a_step_returns_when_bluetoothctl_answers_ok(self) -> None:
        code, err = step("Pairing successful\n", "Pairing successful", "Failed to pair")
        self.assertEqual(code, 0, err)

    def test_a_failure_line_stops_the_run_and_names_the_step(self) -> None:
        code, err = step("Failed to pair: org.bluez.Error.AuthenticationFailed\n", "Pairing successful", "Failed to pair")
        self.assertNotEqual(code, 0)
        self.assertIn("'pair' failed", err)

    def test_a_pin_prompt_stops_the_run_and_nothing_answers_it(self) -> None:
        code, err = step("[agent] Enter PIN code: ", "Pairing successful", "Failed to pair")
        self.assertNotEqual(code, 0)
        self.assertIn("PIN", err)

    def test_an_old_success_line_does_not_satisfy_a_later_step(self) -> None:
        code, err = step("", "Pairing successful", "Failed to pair", seconds=1, old="Pairing successful\n")
        self.assertNotEqual(code, 0)
        self.assertIn("no answer", err)


class DeskBridgeInstall(unittest.TestCase):
    def test_dry_run_prints_the_install_and_runs_nothing(self) -> None:
        code, out, err, called = run(INSTALL, ["--dry-run"])
        self.assertEqual(code, 0, err)
        self.assertEqual(called, "")
        for piece in (
            "mkdir -p",
            "tallow-desk-bridge.service",
            "systemctl --user daemon-reload",
            "systemctl --user enable --now tallow-desk-bridge.service",
        ):
            self.assertIn(piece, out)
        self.assertNotIn("secrets.yaml", out + err)
        self.assertNotIn("setup_iot_ap", out + err)

    def test_remove_dry_run_prints_disable_and_runs_nothing(self) -> None:
        code, out, err, called = run(INSTALL, ["remove", "--dry-run"])
        self.assertEqual(code, 0, err)
        self.assertEqual(called, "")
        self.assertIn("systemctl --user disable --now tallow-desk-bridge.service", out)
        self.assertIn("rm -f", out)
        self.assertIn("daemon-reload", out)


if __name__ == "__main__":
    unittest.main()
