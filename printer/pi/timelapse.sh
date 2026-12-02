#!/usr/bin/env bash
# Record a USB-cam timelapse while a print is active. The user runs this on the Pi.
# It does not restart Klipper or Moonraker, and it sends no G-code.
#
# Usage:
#   ./timelapse.sh install
#   ./timelapse.sh --self-test <dir>
#
# install copies timelapse.py to ~/.local/lib/tallow/timelapse.py, writes the
# user unit tallow-timelapse.service (After=moonraker.service), and enables it.
# It refuses when a print is printing or paused, and when ffmpeg or lingering
# is missing. --self-test writes the unit into <dir> and does not need root.
set -euo pipefail

MODE=""
SELF_DIR=""

usage() {
  sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
}

die() {
  printf 'timelapse.sh: %s\n' "$*" >&2
  exit 1
}

render_unit() {
  local home="$1"
  local dest="$2"
  cat >"$dest" <<EOF
[Unit]
Description=Record a USB-cam timelapse while a print is active
After=moonraker.service

[Service]
Type=simple
ExecStart=${home}/.local/lib/tallow/timelapse.py
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
EOF
}

script_dir() {
  local source
  source="$(readlink -f "$0")"
  dirname "$source"
}

require_idle() {
  local here="$1"
  local state
  state="$(python3 "${here}/timelapse.py" --print-state)" || die "cannot read print_stats from Moonraker"
  case "$state" in
    printing | paused)
      die "a print is ${state}. Wait until the printer is idle."
      ;;
  esac
}

install_unit() {
  local here home unit_dir
  if [[ "$(id -u)" -eq 0 ]]; then
    die "run as the printer user, not root"
  fi
  [[ -n "${USER:-}" ]] || die "USER is empty"
  command -v ffmpeg >/dev/null 2>&1 || die "ffmpeg is not installed. Run: sudo apt-get install -y ffmpeg"
  command -v python3 >/dev/null 2>&1 || die "python3 is not installed"
  command -v systemctl >/dev/null 2>&1 || die "systemctl is not installed"
  local linger
  linger="$(loginctl show-user "$USER" -p Linger 2>/dev/null || true)"
  [[ "$linger" == "Linger=yes" ]] || die "this user does not linger, so the service would stop at logout. Run: sudo loginctl enable-linger ${USER}"
  here="$(script_dir)"
  [[ -f "${here}/timelapse.py" ]] || die "timelapse.py is not next to timelapse.sh"
  require_idle "$here"
  home="${HOME}"
  [[ -n "$home" ]] || die "HOME is empty"
  install -d -m 0755 "${home}/.local/lib/tallow"
  install -m 0755 "${here}/timelapse.py" "${home}/.local/lib/tallow/timelapse.py"
  unit_dir="${home}/.config/systemd/user"
  install -d -m 0755 "$unit_dir"
  render_unit "$home" "${unit_dir}/tallow-timelapse.service"
  export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
  systemctl --user daemon-reload
  systemctl --user enable tallow-timelapse.service
  systemctl --user restart tallow-timelapse.service
  printf '%s\n' "tallow-timelapse.service enabled"
  printf '%s\n' "Klipper and Moonraker were not restarted."
}

self_test() {
  local dir="$1"
  [[ -d "$dir" ]] || die "self-test directory does not exist: ${dir}"
  render_unit "${dir}/home" "${dir}/tallow-timelapse.service"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    install)
      MODE="install"
      ;;
    --self-test)
      shift
      [[ $# -gt 0 ]] || die "--self-test needs a directory"
      MODE="self-test"
      SELF_DIR="$1"
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      die "unknown argument: $1"
      ;;
  esac
  shift
done

if [[ "$MODE" == "self-test" ]]; then
  self_test "$SELF_DIR"
  exit 0
fi

if [[ "$MODE" != "install" ]]; then
  usage >&2
  die "say install or --self-test"
fi

install_unit
