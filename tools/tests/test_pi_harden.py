"""printer/pi/harden.sh address checks and moonraker.conf rewrite."""

from __future__ import annotations

import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HARDEN = ROOT / "printer" / "pi" / "harden.sh"

PREFIX = """\
[server]
host: 0.0.0.0
port: 7125

[authorization]
cors_domains:
    https://my.mainsail.xyz
    http://*.local
"""
OLD_CLIENTS = """\
trusted_clients:
    10.0.0.0/8
    127.0.0.0/8
    169.254.0.0/16
    172.16.0.0/12
    192.168.0.0/16
    FE80::/10
    ::1/128
"""
NEW_CLIENTS = """\
trusted_clients:
    127.0.0.1
    192.168.86.3/32
    192.168.86.10/32
"""
SUFFIX = """\
force_logins: False

# enables partial support of Octoprint API
[octoprint_compat]

[history]
enabled: True
"""
ORIGINAL = PREFIX + OLD_CLIENTS + SUFFIX
EXPECTED = PREFIX + NEW_CLIENTS + SUFFIX


def run(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["bash", str(HARDEN), *args],
        cwd=ROOT,
        check=False,
        capture_output=True,
        text=True,
    )


class PiHarden(unittest.TestCase):
    def test_iot_address_is_refused(self) -> None:
        original = ORIGINAL
        with tempfile.TemporaryDirectory() as tmp:
            conf = Path(tmp) / "moonraker.conf"
            conf.write_text(original)
            result = run(["--self-test", tmp, "--allow", "10.87.0.5"])
            self.assertNotEqual(result.returncode, 0, result.stdout)
            self.assertIn("10.87.0.5", result.stderr)
            self.assertIn("10.87.0.0/24", result.stderr)
            self.assertEqual(conf.read_text(), original)
            self.assertFalse((Path(tmp) / "moonraker.conf.pre-tallow").exists())

    def test_cidr_allow_is_refused(self) -> None:
        result = run(["--self-test", "/tmp", "--allow", "10.0.0.0/8"])
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn("10.0.0.0/8", result.stderr)
        self.assertIn("not a single IPv4 address", result.stderr)

    def test_rewrite_drops_wide_ranges_and_keeps_the_rest(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            conf = Path(tmp) / "moonraker.conf"
            conf.write_text(ORIGINAL)
            result = run(
                ["--self-test", tmp, "--allow", "192.168.86.3", "--allow", "192.168.86.10"]
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            text = conf.read_text()
            self.assertNotIn("10.0.0.0/8", text)
            self.assertEqual(text, EXPECTED)
            backup = Path(tmp) / "moonraker.conf.pre-tallow"
            self.assertEqual(backup.read_text(), ORIGINAL)
            again = run(
                ["--self-test", tmp, "--allow", "192.168.86.3", "--allow", "192.168.86.10"]
            )
            self.assertEqual(again.returncode, 0, again.stderr)
            self.assertEqual(conf.read_text(), EXPECTED)
            self.assertEqual(backup.read_text(), ORIGINAL)
