#!/usr/bin/env bash
# Install the desk status bridge as a user service. Does not edit
# firmware/desk/secrets.yaml and does not change the access point.
#
# The unit runs tools/desk_status.py from ~/Projects/tallow. The token is
# read from data/desk/config.json. It is not passed on the command line.
#
# Usage, from a login session, not as root:
#   ./tools/install_desk_bridge.sh
#   ./tools/install_desk_bridge.sh --dry-run
#   ./tools/install_desk_bridge.sh status
#   ./tools/install_desk_bridge.sh remove
#   ./tools/install_desk_bridge.sh remove --dry-run
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
UNIT_NAME=tallow-desk-bridge.service
SRC="${ROOT}/tools/${UNIT_NAME}"
DEST="${HOME}/.config/systemd/user/${UNIT_NAME}"

die() {
  printf '%s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<EOF
Usage: install_desk_bridge.sh [--dry-run] [install|status|remove]

  install    copy the user unit, reload, and enable it (default)
  status     systemctl --user status
  remove     disable the unit and delete the copy

--dry-run prints every command and runs none. Refuses to run as root.
EOF
}

[[ "$(id -u)" -ne 0 ]] || die "Run this as the login user, not root."

DRY=0
CMD=install
while [[ "$#" -gt 0 ]]; do
  case "$1" in
    --dry-run)
      DRY=1
      shift
      ;;
    install | status | remove)
      CMD="$1"
      shift
      ;;
    -h | --help | help)
      usage
      exit 0
      ;;
    *)
      die "unknown argument: $1"
      ;;
  esac
done

run() {
  if [[ "$DRY" -eq 1 ]]; then
    printf '%s\n' "$*"
    return 0
  fi
  "$@"
}

case "$CMD" in
  install)
    [[ "$ROOT" == "${HOME}/Projects/tallow" ]] \
      || die "The unit runs from ${HOME}/Projects/tallow, but this checkout is ${ROOT}."
    [[ -f "$SRC" ]] || die "missing ${SRC}"
    run mkdir -p "${HOME}/.config/systemd/user"
    run cp "${SRC}" "${DEST}"
    run systemctl --user daemon-reload
    run systemctl --user enable --now "${UNIT_NAME}"
    ;;
  status)
    run systemctl --user --no-pager status "${UNIT_NAME}"
    ;;
  remove)
    if [[ "$DRY" -eq 1 ]]; then
      printf '%s\n' "systemctl --user disable --now ${UNIT_NAME}"
    else
      systemctl --user disable --now "${UNIT_NAME}" || true
    fi
    run rm -f "${DEST}"
    run systemctl --user daemon-reload
    ;;
esac
