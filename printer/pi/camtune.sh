#!/usr/bin/env bash
# Sharpen the printer USB camera and serve it on 127.0.0.1:8080. The user runs
# this on the Pi. It restarts Crowsnest so ustreamer lets go of the camera.
# It does not restart Klipper, Moonraker, or nginx, and it sends no G-code.
#
# Usage:
#   ./camtune.sh install
#   ./camtune.sh --self-test <dir>
#
# install copies camtune.py to ~/.local/lib/tallow/camtune.py, comments out
# [cam 1] in ~/printer_data/config/crowsnest.conf, restarts crowsnest, and
# enables the user unit tallow-camtune.service (Nice=10, CPUQuota=80%).
# It refuses when a print is printing or paused, when ffmpeg is missing, and
# when this user is not in the video group. --self-test writes the unit into
# <dir> and does not need root.
set -euo pipefail

MODE=""
SELF_DIR=""

usage() {
  sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
}

die() {
  printf 'camtune.sh: %s\n' "$*" >&2
  exit 1
}

render_unit() {
  local home="$1"
  local dest="$2"
  cat >"$dest" <<EOF
[Unit]
Description=Sharpen the printer USB camera and serve it on port 8080
After=crowsnest.service

[Service]
Type=simple
ExecStart=${home}/.local/lib/tallow/camtune.py
Restart=on-failure
RestartSec=5
Nice=10
CPUQuota=80%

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
  state="$(python3 "${here}/camtune.py" --print-state)" || die "cannot read print_stats from Moonraker"
  case "$state" in
    printing | paused)
      die "a print is ${state}. Wait until the printer is idle."
      ;;
  esac
}

require_video_group() {
  local groups
  groups="$(id -nG)"
  case " ${groups} " in
    *" video "*) ;;
    *)
      die "this user is not in the video group, so it cannot open the camera. Run: sudo usermod -aG video ${USER} (then log in again)"
      ;;
  esac
}

install_unit() {
  local here home unit_dir crowsnest
  if [[ "$(id -u)" -eq 0 ]]; then
    die "run as the printer user, not root"
  fi
  [[ -n "${USER:-}" ]] || die "USER is empty"
  command -v ffmpeg >/dev/null 2>&1 || die "ffmpeg is not installed. Run: sudo apt-get install -y ffmpeg"
  command -v python3 >/dev/null 2>&1 || die "python3 is not installed"
  command -v systemctl >/dev/null 2>&1 || die "systemctl is not installed"
  command -v sudo >/dev/null 2>&1 || die "sudo is not installed"
  local linger
  linger="$(loginctl show-user "$USER" -p Linger 2>/dev/null || true)"
  [[ "$linger" == "Linger=yes" ]] || die "this user does not linger, so the service would stop at logout. Run: sudo loginctl enable-linger ${USER}"
  require_video_group
  here="$(script_dir)"
  [[ -f "${here}/camtune.py" ]] || die "camtune.py is not next to camtune.sh"
  require_idle "$here"
  home="${HOME}"
  [[ -n "$home" ]] || die "HOME is empty"
  crowsnest="${home}/printer_data/config/crowsnest.conf"
  [[ -f "$crowsnest" ]] || die "crowsnest.conf is missing: ${crowsnest}"
  python3 "${here}/camtune.py" --comment-crowsnest "$crowsnest"
  sudo systemctl restart crowsnest
  install -d -m 0755 "${home}/.local/lib/tallow"
  install -m 0755 "${here}/camtune.py" "${home}/.local/lib/tallow/camtune.py"
  unit_dir="${home}/.config/systemd/user"
  install -d -m 0755 "$unit_dir"
  render_unit "$home" "${unit_dir}/tallow-camtune.service"
  export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
  systemctl --user daemon-reload
  systemctl --user enable tallow-camtune.service
  systemctl --user restart tallow-camtune.service
  printf '%s\n' "tallow-camtune.service enabled"
  printf '%s\n' "Crowsnest was restarted. Klipper, Moonraker, and nginx were not."
}

self_test() {
  local dir="$1"
  [[ -d "$dir" ]] || die "self-test directory does not exist: ${dir}"
  render_unit "${dir}/home" "${dir}/tallow-camtune.service"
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
