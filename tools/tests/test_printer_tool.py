"""tools/printer.sh skeleton. Uses a temp copy of host.env, never the real one."""

from __future__ import annotations

import hashlib
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REAL_ENV = ROOT / "printer" / "ender3" / "host.env"
SUBCOMMANDS = ("validate", "push", "pull", "status", "fw-fetch")


def run(
    args: list[str],
    env_file: Path | None = None,
    extra: dict[str, str] | None = None,
) -> subprocess.CompletedProcess[str]:
    env = os.environ.copy()
    if env_file is not None:
        env["PRINTER_ENV"] = str(env_file)
    if extra:
        env.update(extra)
    return subprocess.run(
        ["bash", str(ROOT / "tools" / "printer.sh"), *args],
        cwd=ROOT,
        check=False,
        capture_output=True,
        text=True,
        env=env,
    )


def filled_env(directory: Path) -> Path:
    copy = directory / "host.env"
    copy.write_text(
        "PRINTER_HOST=tallow-printer\n"
        "PRINTER_SSH_USER=btgrant\n"
        "PRINTER_ADDR=192.168.86.50\n"
        "PRINTER_SERIAL=\n"
        "KLIPPER_COMMIT=\n"
    )
    return copy


GOOD_REMOTE = """\
SERVICE klipper active
SERVICE moonraker active
SERVICE nginx active
SERVICE nftables active
SERVICE log2ram inactive
KLIPPY error
GIT_DESCRIBE v0.13.0-642-g77d5d942e
GIT_REV 77d5d942ed2fb6d3f688114f68d236ccd391bda7
THROTTLED throttled=0x0
NFT eperm
NFT_FILE yes
SERIAL -
TC 127.0.0.1
TC 192.168.86.3/32
TC ::1/128
"""


class PrinterTool(unittest.TestCase):
    def test_help_names_every_subcommand(self) -> None:
        result = run(["--help"])
        self.assertEqual(result.returncode, 0, result.stderr)
        for name in SUBCOMMANDS:
            self.assertIn(name, result.stdout)

    def test_status_refuses_an_empty_address(self) -> None:
        text = REAL_ENV.read_text()
        lines = []
        for line in text.splitlines():
            if line.startswith("PRINTER_ADDR="):
                lines.append("PRINTER_ADDR=")
            else:
                lines.append(line)
        with tempfile.TemporaryDirectory() as tmp:
            copy = Path(tmp) / "host.env"
            copy.write_text("\n".join(lines) + "\n")
            result = run(["status"], copy)
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("PRINTER_ADDR", result.stderr)

    def _status(self, remote: str, env_text: str | None = None) -> tuple[subprocess.CompletedProcess[str], str]:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            env_file = root / "host.env"
            if env_text is None:
                env_file = filled_env(root)
            else:
                env_file.write_text(env_text)
            fixture = root / "remote.txt"
            fixture.write_text(remote)
            result = run(
                ["status"],
                env_file,
                {
                    "PRINTER_STATUS_FIXTURE": str(fixture),
                    "PRINTER_STATUS_SKIP_HTTP": "1",
                },
            )
            return result, env_file.read_text()

    def test_status_accepts_a_narrow_allow_list(self) -> None:
        result, env_text = self._status(GOOD_REMOTE)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("ok   klippy_state error", result.stdout)
        self.assertIn("warn log2ram inactive", result.stdout)
        self.assertIn("ok   nft table inet tallow_printer", result.stdout)
        self.assertIn("ok   trusted_clients 127.0.0.1", result.stdout)
        self.assertIn("ok   trusted_clients ::1/128", result.stdout)
        self.assertNotIn("FAIL", result.stdout)
        self.assertIn("KLIPPER_COMMIT=77d5d942ed2fb6d3f688114f68d236ccd391bda7", env_text)

    def test_status_fails_a_wide_client_and_a_bad_throttle(self) -> None:
        remote = GOOD_REMOTE.replace("TC 192.168.86.3/32\n", "TC 10.0.0.0/8\nTC FE80::/10\n")
        remote = remote.replace("THROTTLED throttled=0x0", "THROTTLED throttled=0x50005")
        remote = remote.replace("SERVICE nftables active", "SERVICE nftables inactive")
        remote = remote.replace("NFT eperm", "NFT missing")
        result, _env_text = self._status(remote)
        self.assertEqual(result.returncode, 1, result.stdout)
        self.assertIn("FAIL trusted_clients 10.0.0.0/8", result.stdout)
        self.assertIn("FAIL trusted_clients FE80::/10", result.stdout)
        self.assertIn("FAIL throttled throttled=0x50005", result.stdout)
        self.assertIn("FAIL nftables inactive", result.stdout)
        self.assertIn("FAIL nft table inet tallow_printer missing", result.stdout)
        self.assertIn("warn log2ram inactive", result.stdout)

    def test_status_records_one_ch340_serial(self) -> None:
        remote = GOOD_REMOTE.replace("SERIAL -\n", "SERIAL usb-1a86_USB_Serial-if00-port0\n")
        result, env_text = self._status(remote)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn(
            "PRINTER_SERIAL=/dev/serial/by-id/usb-1a86_USB_Serial-if00-port0",
            env_text,
        )


COMMIT = "77d5d942ed2fb6d3f688114f68d236ccd391bda7"


def write_env(path: Path, commit: str = COMMIT) -> None:
    path.write_text(
        "PRINTER_HOST=tallow-printer\n"
        "PRINTER_SSH_USER=btgrant\n"
        "PRINTER_ADDR=192.168.86.50\n"
        "PRINTER_SERIAL=\n"
        f"KLIPPER_COMMIT={commit}\n"
    )


def write_dict(data: Path) -> None:
    dest = data / "fw" / "ender3-test"
    dest.mkdir(parents=True)
    (dest / "klipper.dict").write_text("dict\n")


def stats(state: str) -> str:
    return (
        '{"result":{"status":{"print_stats":{"state":"'
        + state
        + '"}},"eventtime":1}}\n'
    )


def write_podman(fake: Path) -> None:
    (fake / "podman").write_text(
        "#!/bin/bash\n"
        "set -euo pipefail\n"
        'if [[ -n "${PRINTER_PODMAN_LOG:-}" ]]; then\n'
        '  printf \'%s\\n\' "$*" >> "$PRINTER_PODMAN_LOG"\n'
        "fi\n"
        'if [[ "$1" == "image" && "${2:-}" == "exists" ]]; then\n'
        '  exit "${PRINTER_PODMAN_EXISTS:-0}"\n'
        "fi\n"
        'if [[ "$1" == "build" ]]; then\n'
        "  exit 0\n"
        "fi\n"
        'if [[ "$1" == "run" ]]; then\n'
        '  if [[ -n "${PRINTER_PODMAN_OUTPUT:-}" ]]; then\n'
        '    printf \'%s\\n\' "$PRINTER_PODMAN_OUTPUT"\n'
        "  fi\n"
        '  exit "${PRINTER_PODMAN_CODE:-0}"\n'
        "fi\n"
        "exit 0\n"
    )
    (fake / "podman").chmod(0o755)


def write_ssh(fake: Path) -> None:
    (fake / "ssh").write_text(
        "#!/bin/bash\n"
        "set -euo pipefail\n"
        "while [[ $# -gt 0 ]]; do\n"
        '  case "$1" in\n'
        "    -o|-p|-i|-F)\n"
        "      shift 2\n"
        "      ;;\n"
        "    -*)\n"
        "      shift\n"
        "      ;;\n"
        "    *)\n"
        "      break\n"
        "      ;;\n"
        "  esac\n"
        "done\n"
        'if [[ "${2:-}" != "bash" || "${3:-}" != "-s" ]]; then\n'
        '  echo "fake ssh: $*" >&2\n'
        "  exit 1\n"
        "fi\n"
        'export HOME="${PI_HOME:?}"\n'
        'exec bash -s "${@:4}"\n'
    )
    (fake / "ssh").chmod(0o755)


def write_scp(fake: Path) -> None:
    (fake / "scp").write_text(
        "#!/bin/bash\n"
        "set -euo pipefail\n"
        "while [[ $# -gt 0 ]]; do\n"
        '  case "$1" in\n'
        "    -o|-P|-i|-F)\n"
        "      shift 2\n"
        "      ;;\n"
        "    -*)\n"
        "      shift\n"
        "      ;;\n"
        "    *)\n"
        "      break\n"
        "      ;;\n"
        "  esac\n"
        "done\n"
        'src="${1:?}"\n'
        'dest="${2:?}"\n'
        'printf \'SCP %s %s\\n\' "$src" "$dest" >> "${PI_SCP_LOG:?}"\n'
        'path="${dest#*:}"\n'
        'if [[ "$path" != /* ]]; then\n'
        '  path="${PI_HOME}/${path}"\n'
        "fi\n"
        'mkdir -p "$(dirname "$path")"\n'
        'cp -a "$src" "$path"\n'
    )
    (fake / "scp").chmod(0o755)


def write_curl(fake: Path) -> None:
    (fake / "curl").write_text(
        "#!/bin/bash\n"
        'cat "${PI_CURL_BODY:?}"\n'
    )
    (fake / "curl").chmod(0o755)


def git(repo: Path, *args: str) -> None:
    subprocess.run(
        [
            "git",
            "-C",
            str(repo),
            "-c",
            "user.email=test@example.com",
            "-c",
            "user.name=Test",
            *args,
        ],
        check=True,
        capture_output=True,
        text=True,
    )


class PrinterSync(unittest.TestCase):
    def _podman_env(self, root: Path, exists: str = "0") -> dict[str, str]:
        fake = root / "bin"
        fake.mkdir()
        write_podman(fake)
        log = root / "podman.log"
        return {
            "PATH": f"{fake}{os.pathsep}{os.environ['PATH']}",
            "PRINTER_DATA_DIR": str(root / "data"),
            "PRINTER_PODMAN_LOG": str(log),
            "PRINTER_PODMAN_EXISTS": exists,
        }

    def test_validate_stock_skips_the_build_when_the_image_exists(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_dict(root / "data")
            env_file = root / "host.env"
            write_env(env_file)
            extra = self._podman_env(root)
            result = run(["validate", "--stock"], env_file, extra)
            text = Path(extra["PRINTER_PODMAN_LOG"]).read_text()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("ok printer-creality-ender3pro-2020.cfg", result.stdout)
        self.assertIn("--network=none", text)
        self.assertIn("printer-creality-ender3pro-2020.cfg", text)
        self.assertIn("/dict/klipper.dict:ro", text)
        self.assertFalse(any(line.startswith("build ") for line in text.splitlines()))

    def test_validate_builds_when_the_image_is_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_dict(root / "data")
            env_file = root / "host.env"
            write_env(env_file)
            extra = self._podman_env(root, exists="1")
            result = run(["validate", "--stock"], env_file, extra)
            text = Path(extra["PRINTER_PODMAN_LOG"]).read_text()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        built = [line for line in text.splitlines() if line.startswith("build ")]
        self.assertEqual(len(built), 1, text)
        self.assertIn(f"KLIPPER_COMMIT={COMMIT}", built[0])
        self.assertIn("--network=none", text)

    def test_validate_mounts_a_config_directory(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_dict(root / "data")
            cfg = root / "cfg"
            cfg.mkdir()
            (cfg / "printer.cfg").write_text("[printer]\n")
            env_file = root / "host.env"
            write_env(env_file)
            extra = self._podman_env(root)
            result = run(["validate", str(cfg)], env_file, extra)
            text = Path(extra["PRINTER_PODMAN_LOG"]).read_text()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn(f"{cfg}:/cfg:ro", text)
        self.assertIn("/cfg/printer.cfg", text)
        self.assertNotIn("printer-creality-ender3pro-2020.cfg", text)

    def test_validate_fails_when_klippy_prints_a_config_error(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_dict(root / "data")
            cfg = root / "cfg"
            cfg.mkdir()
            (cfg / "printer.cfg").write_text("[printer]\n")
            env_file = root / "host.env"
            write_env(env_file)
            extra = self._podman_env(root)
            extra["PRINTER_PODMAN_CODE"] = "0"
            extra["PRINTER_PODMAN_OUTPUT"] = (
                "Config error\nOption 'position_maxx' is not valid in section 'stepper_x'"
            )
            result = run(["validate", str(cfg)], env_file, extra)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Config error", result.stdout)
        self.assertIn("Option 'position_maxx'", result.stdout)

    def _world(self, root: Path) -> dict[str, object]:
        repo = root / "repo"
        pi = root / "pi"
        data = root / "data"
        fake = root / "bin"
        repo.mkdir()
        cfg = pi / "printer_data" / "config"
        cfg.mkdir(parents=True)
        (cfg / "printer.cfg").write_text("printer A\n")
        (cfg / "macros.cfg").write_text("macros A\n")
        (cfg / "moonraker.conf").write_text("moon\n")
        write_dict(data)
        subprocess.run(
            ["git", "init", "-b", "main", str(repo)],
            check=True,
            capture_output=True,
            text=True,
        )
        git(repo, "commit", "--allow-empty", "-m", "init")
        fake.mkdir()
        write_podman(fake)
        write_ssh(fake)
        write_scp(fake)
        write_curl(fake)
        env_file = root / "host.env"
        write_env(env_file)
        curl_body = root / "state.json"
        curl_body.write_text(stats("standby"))
        scp_log = root / "scp.log"
        extra = {
            "PATH": f"{fake}{os.pathsep}{os.environ['PATH']}",
            "PRINTER_CONFIG_DIR": str(repo),
            "PRINTER_DATA_DIR": str(data),
            "PI_HOME": str(pi),
            "PI_SCP_LOG": str(scp_log),
            "PI_CURL_BODY": str(curl_body),
            "PRINTER_PODMAN_LOG": str(root / "podman.log"),
            "PRINTER_PODMAN_EXISTS": "0",
        }
        return {
            "repo": repo,
            "pi_cfg": cfg,
            "data": data,
            "env": env_file,
            "extra": extra,
            "scp": scp_log,
            "curl": curl_body,
        }

    def test_pull_then_push_with_no_drift(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            world = self._world(Path(tmp))
            repo = world["repo"]
            extra = world["extra"]
            env_file = world["env"]
            assert isinstance(repo, Path)
            assert isinstance(extra, dict)
            assert isinstance(env_file, Path)
            dry = run(["pull", "--dry-run"], env_file, extra)
            self.assertEqual(dry.returncode, 0, dry.stdout + dry.stderr)
            self.assertIn("printer.cfg", dry.stdout)
            self.assertIn("macros.cfg", dry.stdout)
            self.assertNotIn("moonraker.conf", dry.stdout)
            self.assertFalse((repo / "printer.cfg").exists())
            pulled = run(["pull"], env_file, extra)
            self.assertEqual(pulled.returncode, 0, pulled.stdout + pulled.stderr)
            self.assertEqual((repo / "printer.cfg").read_text(), "printer A\n")
            self.assertEqual((repo / "macros.cfg").read_text(), "macros A\n")
            self.assertFalse((repo / "moonraker.conf").exists())
            archives = list((world["data"] / "pulled").iterdir())  # type: ignore[operator]
            self.assertEqual(len(archives), 1)
            self.assertFalse((archives[0] / "moonraker.conf").exists())
            (repo / "printer.cfg").write_text("printer B\n")
            scp = world["scp"]
            assert isinstance(scp, Path)
            scp.write_text("")
            pushed = run(["push"], env_file, extra)
            self.assertEqual(pushed.returncode, 0, pushed.stdout + pushed.stderr)
            self.assertIn("In Mainsail, run FIRMWARE_RESTART when idle.", pushed.stdout)
            self.assertIn("printer.cfg", scp.read_text())
            pi_cfg = world["pi_cfg"]
            assert isinstance(pi_cfg, Path)
            self.assertEqual((pi_cfg / "printer.cfg").read_text(), "printer B\n")
            self.assertEqual((pi_cfg / "macros.cfg").read_text(), "macros A\n")
            self.assertEqual((pi_cfg / "moonraker.conf").read_text(), "moon\n")
            self.assertFalse((pi_cfg / ".printer.cfg.tallow-push").exists())
            digest = hashlib.sha256(b"printer B\n").hexdigest()
            self.assertIn(digest, (repo / ".synced").read_text())

    def test_push_refuses_a_save_config_edit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            world = self._world(Path(tmp))
            env_file = world["env"]
            extra = world["extra"]
            assert isinstance(env_file, Path)
            assert isinstance(extra, dict)
            pulled = run(["pull"], env_file, extra)
            self.assertEqual(pulled.returncode, 0, pulled.stdout + pulled.stderr)
            pi_cfg = world["pi_cfg"]
            assert isinstance(pi_cfg, Path)
            (pi_cfg / "printer.cfg").write_text("printer A\n#*# SAVE_CONFIG\n")
            scp = world["scp"]
            assert isinstance(scp, Path)
            scp.write_text("")
            pushed = run(["push"], env_file, extra)
            self.assertNotEqual(pushed.returncode, 0)
            self.assertIn("run tools/printer.sh pull first", pushed.stderr)
            self.assertEqual(scp.read_text(), "")
            self.assertEqual((pi_cfg / "printer.cfg").read_text(), "printer A\n#*# SAVE_CONFIG\n")

    def test_push_refuses_while_printing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            world = self._world(Path(tmp))
            env_file = world["env"]
            extra = world["extra"]
            assert isinstance(env_file, Path)
            assert isinstance(extra, dict)
            pulled = run(["pull"], env_file, extra)
            self.assertEqual(pulled.returncode, 0, pulled.stdout + pulled.stderr)
            curl = world["curl"]
            assert isinstance(curl, Path)
            curl.write_text(stats("printing"))
            scp = world["scp"]
            assert isinstance(scp, Path)
            scp.write_text("")
            pushed = run(["push"], env_file, extra)
            self.assertNotEqual(pushed.returncode, 0)
            self.assertIn("print_stats.state=printing", pushed.stderr)
            self.assertEqual(scp.read_text(), "")

    def test_push_refuses_when_validate_fails(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            world = self._world(Path(tmp))
            env_file = world["env"]
            extra = world["extra"]
            assert isinstance(env_file, Path)
            assert isinstance(extra, dict)
            pulled = run(["pull"], env_file, extra)
            self.assertEqual(pulled.returncode, 0, pulled.stdout + pulled.stderr)
            extra["PRINTER_PODMAN_CODE"] = "0"
            extra["PRINTER_PODMAN_OUTPUT"] = "Config error\nUnknown pin chip name 'probe'"
            scp = world["scp"]
            assert isinstance(scp, Path)
            scp.write_text("")
            pushed = run(["push"], env_file, extra)
            self.assertNotEqual(pushed.returncode, 0)
            self.assertIn("Config error", pushed.stdout)
            self.assertEqual(scp.read_text(), "")

    def test_pull_copies_a_symlinked_mainsail_cfg_as_a_file(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            world = self._world(root)
            pi_cfg = world["pi_cfg"]
            repo = world["repo"]
            env_file = world["env"]
            extra = world["extra"]
            assert isinstance(pi_cfg, Path)
            assert isinstance(repo, Path)
            assert isinstance(env_file, Path)
            assert isinstance(extra, dict)
            target = root / "mainsail-real.cfg"
            target.write_text("# mainsail\n")
            (pi_cfg / "mainsail.cfg").symlink_to(target)
            pulled = run(["pull"], env_file, extra)
            self.assertEqual(pulled.returncode, 0, pulled.stdout + pulled.stderr)
            self.assertIn("mainsail.cfg", pulled.stdout)
            got = repo / "mainsail.cfg"
            self.assertTrue(got.is_file())
            self.assertFalse(got.is_symlink())
            self.assertEqual(got.read_text(), "# mainsail\n")
            self.assertFalse((repo / "moonraker.conf").exists())

    def test_pull_refuses_an_uncommitted_edit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            world = self._world(Path(tmp))
            repo = world["repo"]
            env_file = world["env"]
            extra = world["extra"]
            assert isinstance(repo, Path)
            assert isinstance(env_file, Path)
            assert isinstance(extra, dict)
            (repo / "printer.cfg").write_text("local\n")
            (repo / "macros.cfg").write_text("macros\n")
            git(repo, "add", "printer.cfg", "macros.cfg")
            git(repo, "commit", "-m", "config")
            (repo / "printer.cfg").write_text("local edited\n")
            result = run(["pull"], env_file, extra)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("uncommitted changes", result.stderr)
            self.assertEqual((repo / "printer.cfg").read_text(), "local edited\n")
