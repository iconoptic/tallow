#!/usr/bin/env bash
# Lock down the MainsailOS printer Pi. The user runs this on the Pi (U2).
# Idempotent. It does not restart Klipper or Moonraker, and it does not reboot.
#
# This image has /etc/nftables.conf and no /etc/nftables.d. The script checks
# at run time: it writes /etc/nftables.d/tallow-printer.nft when that directory
# exists and nftables.conf already includes it, and otherwise replaces
# /etc/nftables.conf. It prints which path it used.
#
# Usage:
#   sudo ./harden.sh --allow <ipv4> [--allow <ipv4> ...]
#   sudo ./harden.sh --allow <ipv4> [--allow <ipv4> ...] --dry-run
#   ./harden.sh --self-test <dir> --allow <ipv4> [--allow <ipv4> ...]
#
# --allow is one IPv4 address. A range is refused, and so is any address in
# 10.87.0.0/24. --dry-run prints the changes and writes nothing. --self-test
# checks the addresses and rewrites <dir>/moonraker.conf. It does not need root.
set -euo pipefail

DRY=0
SELF_DIR=""
ALLOWS=()
REWRITE_CHANGED=0
BOOT_CHANGED=0

usage() {
  sed -n '2,17p' "$0" | sed 's/^# \{0,1\}//'
}

die() {
  printf 'harden.sh: %s\n' "$*" >&2
  exit 1
}

valid_ipv4() {
  local ip="$1" oct
  [[ "$ip" =~ ^([0-9]{1,3})\.([0-9]{1,3})\.([0-9]{1,3})\.([0-9]{1,3})$ ]] || return 1
  for oct in "${BASH_REMATCH[1]}" "${BASH_REMATCH[2]}" "${BASH_REMATCH[3]}" "${BASH_REMATCH[4]}"; do
    [[ "$oct" =~ ^0[0-9] ]] && return 1
    ((oct <= 255)) || return 1
  done
}

in_tallow_iot() {
  local ip="$1" o1 o2 o3
  IFS=. read -r o1 o2 o3 _ <<<"$ip"
  [[ "$o1" == 10 && "$o2" == 87 && "$o3" == 0 ]]
}

check_allows() {
  local ip
  [[ ${#ALLOWS[@]} -gt 0 ]] || die "at least one --allow <ipv4> is required"
  for ip in "${ALLOWS[@]}"; do
    if ! valid_ipv4 "$ip"; then
      die "refusing ${ip}: not a single IPv4 address"
    fi
    if in_tallow_iot "$ip"; then
      die "refusing ${ip}: address is in 10.87.0.0/24"
    fi
  done
}

dedupe_allows() {
  local -a out=()
  local -A seen=()
  local ip
  for ip in "${ALLOWS[@]}"; do
    if [[ -z "${seen[$ip]:-}" ]]; then
      seen[$ip]=1
      out+=("$ip")
    fi
  done
  ALLOWS=("${out[@]}")
}

# Replace the [authorization] trusted_clients value. Every other line is copied
# through unchanged. A backup moonraker.conf.pre-tallow is made once.
rewrite_trusted_clients() {
  local conf="$1"
  shift
  local -a addrs=("$@")
  local tmp backup in_auth=0 in_tc=0 replaced=0 line
  [[ -f "$conf" ]] || die "no moonraker.conf at ${conf}"
  tmp="$(mktemp "${conf}.XXXXXX")"
  while IFS= read -r line || [[ -n "$line" ]]; do
    if [[ "$in_tc" -eq 1 ]]; then
      if [[ "$line" =~ ^[[:space:]] && -n "${line//[[:space:]]/}" ]]; then
        continue
      fi
      in_tc=0
    fi
    if [[ "$line" =~ ^\[authorization\][[:space:]]*$ ]]; then
      in_auth=1
      printf '%s\n' "$line" >>"$tmp"
      continue
    fi
    if [[ "$in_auth" -eq 1 && "$line" =~ ^\[ ]]; then
      in_auth=0
    fi
    if [[ "$in_auth" -eq 1 && "$line" =~ ^trusted_clients:[[:space:]]*$ ]]; then
      emit_trusted_clients "$tmp" "${addrs[@]}"
      in_tc=1
      replaced=1
      continue
    fi
    if [[ "$in_auth" -eq 1 && "$line" =~ ^trusted_clients:[[:space:]]+[^[:space:]] ]]; then
      emit_trusted_clients "$tmp" "${addrs[@]}"
      in_tc=1
      replaced=1
      continue
    fi
    printf '%s\n' "$line" >>"$tmp"
  done <"$conf"
  if [[ "$replaced" -eq 0 ]]; then
    rm -f "$tmp"
    die "moonraker.conf has no [authorization] trusted_clients"
  fi
  backup="${conf}.pre-tallow"
  if [[ ! -e "$backup" ]]; then
    cp -p "$conf" "$backup"
  fi
  if cmp -s "$tmp" "$conf"; then
    rm -f "$tmp"
    return 0
  fi
  chmod --reference="$conf" "$tmp"
  mv "$tmp" "$conf"
  REWRITE_CHANGED=1
}

emit_trusted_clients() {
  local dest="$1"
  shift
  local addr
  printf 'trusted_clients:\n' >>"$dest"
  printf '    127.0.0.1\n' >>"$dest"
  for addr in "$@"; do
    printf '    %s/32\n' "$addr" >>"$dest"
  done
}

render_nft() {
  local mode="$1"
  local elems="" addr
  for addr in "${ALLOWS[@]}"; do
    if [[ -z "$elems" ]]; then
      elems="$addr"
    else
      elems="${elems}, ${addr}"
    fi
  done
  if [[ "$mode" == "full" ]]; then
    printf '%s\n' '#!/usr/sbin/nft -f' '' 'flush ruleset' ''
  fi
  cat <<EOF
table inet tallow_printer {
    set allow {
        type ipv4_addr
        elements = { ${elems} }
    }

    chain input {
        type filter hook input priority filter; policy drop;
        iifname "lo" accept
        ct state established,related accept
        meta l4proto icmp icmp type echo-request accept
        udp sport 67 udp dport 68 accept
        ip saddr @allow tcp dport { 22, 80, 7125 } accept
    }

    chain output {
        type filter hook output priority filter; policy accept;
    }
}
EOF
}

# Echo "full <path>" or "snippet <path>".
nft_target() {
  if [[ -d /etc/nftables.d && -f /etc/nftables.conf ]] && grep -q 'nftables\.d' /etc/nftables.conf; then
    printf '%s\n' "snippet /etc/nftables.d/tallow-printer.nft"
  else
    printf '%s\n' "full /etc/nftables.conf"
  fi
}

boot_config_path() {
  if [[ -f /boot/firmware/config.txt ]]; then
    printf '%s\n' /boot/firmware/config.txt
  elif [[ -f /boot/config.txt ]]; then
    printf '%s\n' /boot/config.txt
  else
    die "no /boot/firmware/config.txt or /boot/config.txt"
  fi
}

printer_user() {
  local shopts p base
  local -a matches=()
  if [[ -n "${SUDO_USER:-}" && "$SUDO_USER" != "root" ]]; then
    printf '%s\n' "$SUDO_USER"
    return
  fi
  shopts="$(shopt -p nullglob || true)"
  shopt -s nullglob
  for p in /home/*/printer_data/config/moonraker.conf; do
    base="$(basename "$(dirname "$(dirname "$(dirname "$p")")")")"
    matches+=("$base")
  done
  eval "$shopts"
  if [[ ${#matches[@]} -eq 1 ]]; then
    printf '%s\n' "${matches[0]}"
    return
  fi
  die "cannot tell which user owns printer_data; run sudo ./harden.sh as that user"
}

moonraker_conf() {
  local user home
  user="$(printer_user)"
  home="$(getent passwd "$user" | cut -d: -f6)"
  [[ -n "$home" ]] || die "no home directory for ${user}"
  printf '%s\n' "${home}/printer_data/config/moonraker.conf"
}

key_count() {
  local file="$1" n
  [[ -f "$file" ]] || {
    printf '0\n'
    return
  }
  n="$(grep -cE '^[^#[:space:]].+' "$file" || true)"
  printf '%s\n' "${n:-0}"
}

ensure_overlay_line() {
  local file="$1" line="$2" last
  if grep -qxF "$line" "$file"; then
    return 1
  fi
  last="$(tail -c 1 "$file" || true)"
  if [[ -n "$last" ]]; then
    printf '\n' >>"$file"
  fi
  printf '%s\n' "$line" >>"$file"
  return 0
}

apply_boot() {
  local file="$1" line
  for line in "dtoverlay=disable-wifi" "dtoverlay=disable-bt"; do
    if ensure_overlay_line "$file" "$line"; then
      BOOT_CHANGED=1
      printf 'boot: added %s to %s\n' "$line" "$file"
    else
      printf 'boot: %s already in %s\n' "$line" "$file"
    fi
  done
}

apply_unattended() {
  local status f
  status="$(dpkg-query -W -f '${Status}' unattended-upgrades 2>/dev/null || true)"
  if [[ "$status" != *"install ok installed"* ]]; then
    printf '%s\n' "unattended-upgrades is not installed"
    return
  fi
  systemctl disable --now unattended-upgrades.service >/dev/null 2>&1 || true
  f=/etc/apt/apt.conf.d/20auto-upgrades
  if [[ -f "$f" ]] && grep -q 'Unattended-Upgrade "0"' "$f"; then
    :
  elif [[ -f "$f" ]] && grep -q 'Unattended-Upgrade "1"' "$f"; then
    sed -i 's/Unattended-Upgrade "1"/Unattended-Upgrade "0"/' "$f"
  else
    printf '%s\n' 'APT::Periodic::Unattended-Upgrade "0";' >>"$f"
  fi
  printf '%s\n' "unattended-upgrades is disabled"
}

apply_ssh() {
  local user home keys n drop desired sshd_bin prev
  user="$(printer_user)"
  home="$(getent passwd "$user" | cut -d: -f6)"
  keys="${home}/.ssh/authorized_keys"
  n="$(key_count "$keys")"
  if [[ "$n" -lt 1 ]]; then
    die "refusing to disable password login: no authorized_keys line for ${user}"
  fi
  mkdir -p /etc/ssh/sshd_config.d
  if [[ -f /etc/ssh/sshd_config ]] && ! grep -qE '^[[:space:]]*Include[[:space:]]+/etc/ssh/sshd_config\.d/\*\.conf[[:space:]]*$' /etc/ssh/sshd_config; then
    printf '\n%s\n' 'Include /etc/ssh/sshd_config.d/*.conf' >>/etc/ssh/sshd_config
    printf '%s\n' "sshd: added Include for /etc/ssh/sshd_config.d"
  fi
  drop=/etc/ssh/sshd_config.d/00-tallow-printer.conf
  desired=$'PasswordAuthentication no\n'
  prev=""
  if [[ -f "$drop" ]]; then
    prev="$(cat "$drop")"
  fi
  if [[ "$prev" != "$desired" ]]; then
    printf '%s' "$desired" >"$drop"
    chmod 644 "$drop"
  fi
  sshd_bin="$(command -v sshd || true)"
  if [[ -z "$sshd_bin" && -x /usr/sbin/sshd ]]; then
    sshd_bin=/usr/sbin/sshd
  fi
  [[ -n "$sshd_bin" ]] || die "sshd not found"
  if ! "$sshd_bin" -t; then
    if [[ -n "$prev" ]]; then
      printf '%s' "$prev" >"$drop"
    else
      rm -f "$drop"
    fi
    die "sshd rejected the drop-in; restored the previous file and did not reload"
  fi
  systemctl reload ssh
  printf '%s\n' "sshd: PasswordAuthentication no for ${user} (${n} authorized_keys line(s))"
}

ensure_nftables() {
  if [[ -x /usr/sbin/nft ]]; then
    return 0
  fi
  if [[ "$DRY" -eq 1 ]]; then
    printf '%s\n' "would install nftables"
    return 0
  fi
  printf '%s\n' "installing nftables"
  apt-get update
  DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends nftables
}

apply_nft() {
  local target mode dest tmp
  ensure_nftables
  target="$(nft_target)"
  mode="${target%% *}"
  dest="${target#* }"
  tmp="$(mktemp)"
  render_nft "$mode" >"$tmp"
  if [[ "$mode" == "full" ]]; then
    printf 'nftables: %s (no include directory)\n' "$dest"
  else
    printf 'nftables: %s (include directory present)\n' "$dest"
  fi
  if [[ ! -x /usr/sbin/nft ]]; then
    rm -f "$tmp"
    die "nft is not installed"
  fi
  if ! /usr/sbin/nft -c -f "$tmp"; then
    rm -f "$tmp"
    die "nftables rejected the ruleset; left the existing file in place"
  fi
  if [[ -f "$dest" ]] && cmp -s "$tmp" "$dest"; then
    rm -f "$tmp"
  else
    install -m 644 "$tmp" "$dest"
    rm -f "$tmp"
  fi
  systemctl enable nftables.service
  if systemctl is-active --quiet nftables.service; then
    systemctl reload nftables.service
  else
    systemctl start nftables.service
  fi
  printf '%s\n' "nftables.service enabled"
}

print_followup() {
  printf '%s\n' "Klipper and Moonraker were not restarted."
  if [[ "$REWRITE_CHANGED" -eq 1 ]]; then
    printf '%s\n' "When the printer is idle:"
    printf '%s\n' "  sudo systemctl restart moonraker"
  fi
  if [[ "$BOOT_CHANGED" -eq 1 ]]; then
    printf '%s\n' "reboot needed"
    printf '%s\n' "  sudo reboot"
  fi
}

dry_run() {
  local target mode dest boot user home conf keys n shown="" addr
  target="$(nft_target)"
  mode="${target%% *}"
  dest="${target#* }"
  boot="$(boot_config_path)"
  user="$(printer_user)"
  home="$(getent passwd "$user" | cut -d: -f6)"
  conf="${home}/printer_data/config/moonraker.conf"
  keys="${home}/.ssh/authorized_keys"
  n="$(key_count "$keys")"
  printf 'dry-run: allow %s\n' "${ALLOWS[*]}"
  if [[ "$mode" == "full" ]]; then
    printf 'dry-run: would write %s (no include directory)\n' "$dest"
  else
    printf 'dry-run: would write %s (include directory present)\n' "$dest"
  fi
  render_nft "$mode"
  printf 'dry-run: moonraker %s\n' "$conf"
  if [[ -f "${conf}.pre-tallow" ]]; then
    printf '%s\n' "dry-run: backup already exists"
  else
    printf '%s\n' "dry-run: would create ${conf}.pre-tallow once"
  fi
  for addr in "${ALLOWS[@]}"; do
    shown+=" ${addr}/32"
  done
  printf 'dry-run: trusted_clients would become 127.0.0.1%s\n' "$shown"
  printf 'dry-run: boot file %s\n' "$boot"
  printf '%s\n' "dry-run: would ensure dtoverlay=disable-wifi and dtoverlay=disable-bt"
  if dpkg-query -W -f '${Status}' unattended-upgrades 2>/dev/null | grep -q 'install ok installed'; then
    printf '%s\n' "dry-run: unattended-upgrades is installed and would be disabled"
  else
    printf '%s\n' "unattended-upgrades is not installed"
  fi
  printf 'dry-run: authorized_keys lines for %s: %s\n' "$user" "$n"
  if [[ "$n" -lt 1 ]]; then
    die "refusing to disable password login: no authorized_keys line for ${user}"
  fi
  printf '%s\n' "dry-run: would write /etc/ssh/sshd_config.d/00-tallow-printer.conf and reload ssh"
  printf '%s\n' "dry-run: Klipper and Moonraker would not be restarted, and the Pi would not reboot"
}

self_test() {
  local conf="${SELF_DIR}/moonraker.conf"
  [[ -d "$SELF_DIR" ]] || die "self-test directory does not exist: ${SELF_DIR}"
  check_allows
  dedupe_allows
  if [[ -f "$conf" ]]; then
    rewrite_trusted_clients "$conf" "${ALLOWS[@]}"
  fi
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --allow)
      shift
      [[ $# -gt 0 ]] || die "--allow needs an address"
      ALLOWS+=("$1")
      ;;
    --dry-run)
      DRY=1
      ;;
    --self-test)
      shift
      [[ $# -gt 0 ]] || die "--self-test needs a directory"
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

if [[ -n "$SELF_DIR" ]]; then
  self_test
  exit 0
fi

if [[ "$(id -u)" -ne 0 ]]; then
  die "run as root: sudo ./harden.sh --allow <ipv4>"
fi

check_allows
dedupe_allows
printf 'allow: %s\n' "${ALLOWS[*]}"

if [[ "$DRY" -eq 1 ]]; then
  dry_run
  exit 0
fi

conf_path="$(moonraker_conf)"
[[ -f "$conf_path" ]] || die "no moonraker.conf at ${conf_path}"
rewrite_trusted_clients "$conf_path" "${ALLOWS[@]}"
printf 'moonraker: updated trusted_clients in %s\n' "$conf_path"

boot_path="$(boot_config_path)"
apply_boot "$boot_path"
apply_unattended
apply_ssh
apply_nft
print_followup
