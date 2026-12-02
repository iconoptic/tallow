#!/usr/bin/env bash
# Put the Cync bulb on the isolated network with a local stand-in for its cloud.
#
# The bulb is a Wi-Fi + Bluetooth bulb that dials Cync's cloud. On tallow-iot every
# name answers 0.0.0.0, so it would reach nothing. This script makes exactly the
# Cync names answer this host, opens one TCP port for exactly that bulb, and runs a
# TLS front that hands the bulb's connection to the stand-in cloud inside `tallowd
# panel` (host/tallowd/src/panel/cync_cloud.rs). Nothing here reaches the internet.
#
# Usage:
#   tools/cync_sandbox.sh up        network side + TLS front. Uses sudo for the AP script.
#   tools/cync_sandbox.sh status    what is set, what the bulb is doing
#   tools/cync_sandbox.sh down      take it all back out
#
# The bulb's Wi-Fi MAC and the address it is held to are below. After `up`, reset the
# bulb and run `tallowd cync provision` (docs/devices/cync-bulb.md#sandbox-plan).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
AP="${ROOT}/tools/setup_iot_ap.sh"
WIFI_MAC="78:6d:eb:1f:f0:2e"
BULB_IP="10.87.0.30"
AP_ADDR="10.87.0.1"
PORT=23779
TLS_DIR="${ROOT}/secrets/cync/tls"
UNIT_DIR="${HOME}/.config/systemd/user"
UNIT="tallow-cync-tls.service"
# The vendor names the bulb resolves. Read the real list from dnsmasq's log on the
# first join; these are the two families the reference project redirects.
DOMAINS=(gelighting.com xlink.cn)

log() { printf '%s\n' "$*"; }
die() { printf 'cync_sandbox: %s\n' "$*" >&2; exit 1; }

ensure_dirs() {
  if [[ ! -d "${ROOT}/secrets/cync" ]]; then
    sudo install -d -o "$(id -u)" -g "$(id -g)" -m 0700 "${ROOT}/secrets/cync"
  fi
  install -d -m 0700 "$TLS_DIR"
}

ensure_cert() {
  if [[ -f "${TLS_DIR}/cert.pem" && -f "${TLS_DIR}/key.pem" ]]; then
    return
  fi
  # The bulb does not check it. A name is there so a TLS stack that insists has one.
  openssl req -x509 -newkey rsa:2048 -nodes -days 3650 -sha256 \
    -subj "/CN=cm.gelighting.com" \
    -addext "subjectAltName=DNS:cm.gelighting.com,DNS:cm-sec.gelighting.com,DNS:*.xlink.cn" \
    -keyout "${TLS_DIR}/key.pem" -out "${TLS_DIR}/cert.pem" 2>/dev/null
  chmod 0600 "${TLS_DIR}/key.pem" "${TLS_DIR}/cert.pem"
  log "made a self-signed certificate in ${TLS_DIR}"
}

install_unit() {
  install -d -m 0755 "$UNIT_DIR"
  cat >"${UNIT_DIR}/${UNIT}" <<EOF
[Unit]
Description=TLS front for the Cync stand-in cloud
After=network.target

[Service]
ExecStart=/usr/bin/python3 ${ROOT}/tools/cync_tls_front.py --cert ${TLS_DIR}/cert.pem --key ${TLS_DIR}/key.pem --listen ${AP_ADDR}:${PORT} --upstream 127.0.0.1:23778
Restart=always
RestartSec=5

[Install]
WantedBy=default.target
EOF
  systemctl --user daemon-reload
  systemctl --user enable --now "$UNIT"
}

cmd_up() {
  [[ -x "$AP" ]] || die "missing ${AP}"
  ensure_dirs
  ensure_cert
  log "network: allow and hold the bulb, name the Cync hosts, open one port"
  sudo "$AP" allow "$WIFI_MAC"
  sudo "$AP" reserve "$WIFI_MAC" "$BULB_IP"
  local domain
  for domain in "${DOMAINS[@]}"; do
    sudo "$AP" redirect "$domain" "$AP_ADDR"
  done
  sudo "$AP" host-port "$BULB_IP" "$PORT"
  install_unit
  log "up. Next: reset the bulb, then: host/target/release/tallowd cync scan"
}

cmd_status() {
  log "== accept list"
  grep -i "$WIFI_MAC" "${ROOT}/secrets/iot-ap/accept_macs" 2>/dev/null || log "(bulb Wi-Fi MAC not on the AP accept list)"
  log "== reservation"
  grep -i "$WIFI_MAC" "${ROOT}/secrets/iot-ap/reservations" 2>/dev/null || log "(none)"
  log "== redirects"
  cat "${ROOT}/secrets/iot-ap/redirects" 2>/dev/null || log "(none)"
  log "== firewall rich rules on the zone"
  sudo firewall-cmd --zone=tallow-iot --list-rich-rules 2>/dev/null || true
  log "== TLS front"
  systemctl --user is-active "$UNIT" 2>/dev/null || true
  journalctl --user -u "$UNIT" -n 8 --no-pager 2>/dev/null || true
  log "== bulb on the AP"
  ip neigh show 2>/dev/null | grep -i "$WIFI_MAC" || log "(not seen on the AP)"
  log "== last frames"
  tail -n 6 "${ROOT}/data/cync/frames.log" 2>/dev/null || log "(no frames yet)"
}

cmd_down() {
  systemctl --user disable --now "$UNIT" 2>/dev/null || true
  rm -f "${UNIT_DIR}/${UNIT}"
  systemctl --user daemon-reload
  sudo "$AP" host-port-close "$BULB_IP" "$PORT" || true
  local domain
  for domain in "${DOMAINS[@]}"; do
    sudo "$AP" unredirect "$domain" || true
  done
  sudo "$AP" unreserve "$WIFI_MAC" || true
  sudo "$AP" revoke "$WIFI_MAC" || true
  log "down. The certificate stays in ${TLS_DIR}."
}

case "${1:-}" in
  up) cmd_up ;;
  status) cmd_status ;;
  down) cmd_down ;;
  *) sed -n '2,17p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
