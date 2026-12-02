#!/usr/bin/env bash
# Let the panel user open the Brother PT-D600 (USB 04f9:2074).
# Writes /etc/udev/rules.d/70-tallow-pt-d600.rules and adds the invoking
# user to the lp group. The panel opens /dev/bus/usb, not /dev/usb/lp0.
# Idempotent. Does not restart the panel.
#
# A group change applies to new logins. Log in again before the panel
# can open the printer without root.
#
# Usage: sudo ./tools/setup_pt_d600.sh
set -euo pipefail

RULE=/etc/udev/rules.d/70-tallow-pt-d600.rules
BODY='# Brother PT-D600. The panel runs under sg dialout.
SUBSYSTEM=="usb", ATTR{idVendor}=="04f9", ATTR{idProduct}=="2074", MODE="0660", GROUP="dialout"
'
SUDO_USER=btgrant

if [[ "$(id -u)" -ne 0 ]]; then
  printf 'Run as root: sudo %s\n' "$0" >&2
  exit 1
fi

if [[ ! -f "$RULE" ]] || ! cmp -s "$RULE" <(printf '%s' "$BODY"); then
  printf '%s' "$BODY" >"$RULE"
  printf 'wrote %s\n' "$RULE"
else
  printf 'rule already installed: %s\n' "$RULE"
fi

if [[ -n "${SUDO_USER:-}" && "${SUDO_USER}" != root ]]; then
  if id -nG "$SUDO_USER" | tr ' ' '\n' | grep -qx lp; then
    printf '%s is already in lp\n' "$SUDO_USER"
  else
    usermod -aG lp "$SUDO_USER"
    printf 'added %s to lp; log in again before the panel can open the printer\n' "$SUDO_USER"
  fi
fi

udevadm control --reload
udevadm trigger --subsystem-match=usb --attr-match=idVendor=04f9 --attr-match=idProduct=2074
printf 'udev reloaded\n'
