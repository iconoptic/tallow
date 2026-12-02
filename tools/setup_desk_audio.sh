#!/usr/bin/env bash
# Pair one named receiver on the TP-Link UB500 (2357:0604).
# The Realtek combo (0bda:d723) is the access point and the IoT Bluetooth
# seed. This host's default controller is that combo, and bluetoothctl 5.87
# has no --controller flag (it has select). The script selects the UB500
# and sends power, scan, pair, trust, connect, and remove only after show
# reports that controller. It never rfkills, and it never edits
# secrets/iot-ble/accept_macs.
#
# bluetoothctl registers an agent and then marks every adapter pairable.
# While a bluetoothctl process is open, this script keeps setting the
# combo's Pairable and Discoverable properties back to false. It does not
# scan, pair, trust, connect, or remove on the combo.
#
# Idempotent. Pairable is turned off on every exit, including an error.
# The UB500's PairableTimeout is 60 seconds.
#
# Usage:
#   ./tools/setup_desk_audio.sh status
#   ./tools/setup_desk_audio.sh status --adapter hci1
#   ./tools/setup_desk_audio.sh pair aa:bb:cc:dd:ee:ff
#   ./tools/setup_desk_audio.sh forget aa:bb:cc:dd:ee:ff
#   ./tools/setup_desk_audio.sh --dry-run pair aa:bb:cc:dd:ee:ff
#   ./tools/setup_desk_audio.sh --help
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Bind by USB id. HCI numbers move. The audio stick is not the combo.
AUDIO_VID=2357
AUDIO_PID=0604
COMBO_VID=0bda
COMBO_PID=d723

DRY=0
ADAPTER=""
LIVE_HCI=""
LIVE_ADDR=""
LIVE_COMBO=""
LIVE_LOG=""
PIN_PID=""
WATCH_PID=""
CAT_PID=""

usage() {
  cat <<EOF
Usage: setup_desk_audio.sh [--dry-run] <command>

  status [--adapter hciN]   print the UB500, its paired devices, and the
                             receiver if data/desk/config.json has one.
                             Read-only. --adapter is only for status.
  pair MAC                   power the UB500, pair that one address, trust
                             it, and connect it. Pairable stays off after.
  forget MAC                 remove that one address from the UB500.

--dry-run prints the bluetoothctl commands and sends none. It does not
need a Bluetooth adapter. MAC is six colon-separated hex bytes.
EOF
}

log() {
  printf '==> %s\n' "$*"
}

die() {
  printf 'setup_desk_audio: %s\n' "$*" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || die "missing command: $1"
}

norm_mac() {
  local mac="${1,,}"
  if [[ ! "$mac" =~ ^([0-9a-f]{2}:){5}[0-9a-f]{2}$ ]]; then
    die "MAC must look like aa:bb:cc:dd:ee:ff"
  fi
  printf '%s\n' "$mac"
}

# Print "vid pid" for the USB device that owns this sysfs path.
usb_ids_from() {
  local path="$1" i
  path="$(readlink -f "$path")"
  for i in 1 2 3 4 5 6 7 8; do
    if [[ -f "${path}/idVendor" && -f "${path}/idProduct" ]]; then
      printf '%s %s\n' \
        "$(tr -d '[:space:]' <"${path}/idVendor")" \
        "$(tr -d '[:space:]' <"${path}/idProduct")"
      return 0
    fi
    [[ "$path" == "/" ]] && break
    path="$(dirname "$path")"
  done
  return 1
}

# Print hci names whose parent USB device matches vid:pid.
# Connection nodes such as hci0:16 are not controllers.
usb_hcis() {
  local vid="$1" pid="$2" h name ids hv hp
  local shopts
  shopts="$(shopt -p nullglob || true)"
  shopt -s nullglob
  for h in /sys/class/bluetooth/hci*; do
    [[ -d "$h" ]] || continue
    name="$(basename "$h")"
    [[ "$name" =~ ^hci[0-9]+$ ]] || continue
    ids="$(usb_ids_from "${h}/device")" || continue
    read -r hv hp <<<"$ids"
    if [[ "$hv" == "$vid" && "$hp" == "$pid" ]]; then
      printf '%s\n' "$name"
    fi
  done
  eval "$shopts"
  return 0
}

# Print the one controller for vid:pid. Empty and return 1 when none.
# Exit when several match.
one_hci() {
  local vid="$1" pid="$2"
  local -a found=()
  mapfile -t found < <(usb_hcis "$vid" "$pid")
  if [[ "${#found[@]}" -gt 1 ]]; then
    die "USB ${vid}:${pid} has more than one Bluetooth controller"
  fi
  if [[ "${#found[@]}" -eq 0 ]]; then
    return 1
  fi
  printf '%s\n' "${found[0]}"
}

hci_usb_ok() {
  local hci="$1" vid="$2" pid="$3" ids hv hp
  [[ -d "/sys/class/bluetooth/${hci}" ]] || return 1
  ids="$(usb_ids_from "/sys/class/bluetooth/${hci}/device")" || return 1
  read -r hv hp <<<"$ids"
  [[ "$hv" == "$vid" && "$hp" == "$pid" ]]
}

require_audio() {
  local hci=""
  hci="$(one_hci "$AUDIO_VID" "$AUDIO_PID")" || die "UB500 is missing (USB ${AUDIO_VID}:${AUDIO_PID})"
  hci_usb_ok "$hci" "$AUDIO_VID" "$AUDIO_PID" || die "refusing adapter that is not USB ${AUDIO_VID}:${AUDIO_PID}"
  printf '%s\n' "$hci"
}

hci_address() {
  local hci="$1" raw
  raw="$(busctl --json=short get-property org.bluez "/org/bluez/${hci}" org.bluez.Adapter1 Address 2>/dev/null || true)"
  [[ -n "$raw" ]] || return 1
  python3 -c 'import json,sys; print(json.loads(sys.argv[1])["data"])' "$raw"
}

# bluetoothctl's agent marks every adapter pairable. Keep the combo closed.
keep_combo_closed() {
  local hci="$1"
  while true; do
    busctl set-property org.bluez "/org/bluez/${hci}" org.bluez.Adapter1 Pairable b false >/dev/null 2>&1 || true
    busctl set-property org.bluez "/org/bluez/${hci}" org.bluez.Adapter1 Discoverable b false >/dev/null 2>&1 || true
    sleep 0.25
  done
}

close_audio_pairable() {
  local hci="$1"
  [[ -n "$hci" ]] || return 0
  busctl set-property org.bluez "/org/bluez/${hci}" org.bluez.Adapter1 Pairable b false >/dev/null 2>&1 || true
  busctl set-property org.bluez "/org/bluez/${hci}" org.bluez.Adapter1 Discoverable b false >/dev/null 2>&1 || true
}

cleanup_live() {
  local status=$?
  trap - EXIT
  if [[ -n "${BT[1]:-}" ]]; then
    printf '%s\n' "scan off" "pairable off" "quit" >&"${BT[1]}" 2>/dev/null || true
  fi
  close_audio_pairable "$LIVE_HCI"
  if [[ -n "$LIVE_COMBO" ]]; then
    busctl set-property org.bluez "/org/bluez/${LIVE_COMBO}" org.bluez.Adapter1 Pairable b false >/dev/null 2>&1 || true
    busctl set-property org.bluez "/org/bluez/${LIVE_COMBO}" org.bluez.Adapter1 Discoverable b false >/dev/null 2>&1 || true
  fi
  if [[ -n "$WATCH_PID" ]]; then
    kill "$WATCH_PID" 2>/dev/null || true
    wait "$WATCH_PID" 2>/dev/null || true
  fi
  if [[ -n "$PIN_PID" ]]; then
    kill "$PIN_PID" 2>/dev/null || true
    wait "$PIN_PID" 2>/dev/null || true
  fi
  if [[ -n "$CAT_PID" ]]; then
    kill "$CAT_PID" 2>/dev/null || true
    wait "$CAT_PID" 2>/dev/null || true
  fi
  if [[ -n "${BT_PID:-}" ]]; then
    kill "$BT_PID" 2>/dev/null || true
    wait "$BT_PID" 2>/dev/null || true
  fi
  if [[ -n "$LIVE_LOG" ]]; then
    rm -f "$LIVE_LOG"
  fi
  exit "$status"
}

begin_live() {
  local hci addr combo=""
  need_cmd busctl
  need_cmd bluetoothctl
  need_cmd python3
  need_cmd stdbuf
  hci="$(require_audio)"
  addr="$(hci_address "$hci")" || die "UB500 has no Bluetooth address"
  [[ -n "$addr" ]] || die "UB500 has no Bluetooth address"
  if combo="$(one_hci "$COMBO_VID" "$COMBO_PID")"; then
    if [[ "$combo" == "$hci" ]]; then
      die "refusing to continue: the audio adapter and the other stick are the same controller"
    fi
  else
    combo=""
  fi
  LIVE_HCI="$hci"
  LIVE_ADDR="$addr"
  LIVE_COMBO="$combo"
  umask 077
  LIVE_LOG="$(mktemp)"
  if [[ -n "$combo" ]]; then
    busctl set-property org.bluez "/org/bluez/${combo}" org.bluez.Adapter1 Pairable b false >/dev/null 2>&1 || true
    busctl set-property org.bluez "/org/bluez/${combo}" org.bluez.Adapter1 Discoverable b false >/dev/null 2>&1 || true
    keep_combo_closed "$combo" &
    PIN_PID=$!
  fi
  busctl set-property org.bluez "/org/bluez/${hci}" org.bluez.Adapter1 Discoverable b false >/dev/null 2>&1 || true
  busctl set-property org.bluez "/org/bluez/${hci}" org.bluez.Adapter1 PairableTimeout u 60 >/dev/null 2>&1 || true
  trap cleanup_live EXIT
  coproc BT { stdbuf -oL -eL bluetoothctl --timeout 150 2>&1; }
  stdbuf -o0 cat <&"${BT[0]}" >"$LIVE_LOG" &
  CAT_PID=$!
}

bt_send() {
  printf '%s\n' "$1" >&"${BT[1]}"
}

wait_log() {
  local needle="$1" seconds="$2" start="${SECONDS}"
  while (( SECONDS - start < seconds )); do
    if grep -a -q -F -- "$needle" "$LIVE_LOG"; then
      return 0
    fi
    sleep 0.2
  done
  return 1
}

# select, then show. Refuse to send anything else until show names this address.
confirm_selected() {
  local addr="$1"
  bt_send "select ${addr}"
  bt_send "show"
  if ! wait_log "Controller ${addr} (public)" 5; then
    die "could not select the UB500; no power, scan, or pair command was sent"
  fi
}

mac_visible() {
  local mac="$1"
  if grep -a -q -i -F -- "$mac" "$LIVE_LOG"; then
    return 0
  fi
  # The IoT seed may have heard the receiver. Only the UB500's own tree counts.
  busctl --json=short call org.bluez / org.freedesktop.DBus.ObjectManager GetManagedObjects 2>/dev/null \
    | python3 -c 'import json,sys
mac=sys.argv[1].upper()
prefix="/org/bluez/%s/" % sys.argv[2]
try:
    tree=json.load(sys.stdin)["data"][0]
except Exception:
    raise SystemExit(1)
for path, ifaces in tree.items():
    if not str(path).startswith(prefix):
        continue
    dev=ifaces.get("org.bluez.Device1") or {}
    addr=dev.get("Address") or {}
    if isinstance(addr, dict):
        addr=addr.get("data")
    if str(addr).upper()==mac:
        raise SystemExit(0)
raise SystemExit(1)' "$mac" "$LIVE_HCI" >/dev/null 2>&1
}

# Send one bluetoothctl command and wait for its answer in the log. bluetoothctl
# answers pair, trust, and connect later than it reads the next line, and quit
# cancels a pairing that is still running, so nothing is sent blind. The ok and
# bad patterns are extended regexes. A PIN or passkey prompt stops the run: the
# script has no terminal to answer it, and it does not guess a PIN.
bt_step() {
  local cmd="$1" ok="$2" bad="$3" seconds="$4" start="${SECONDS}" mark new
  mark="$(wc -l <"$LIVE_LOG")"
  bt_send "$cmd"
  while (( SECONDS - start < seconds )); do
    new="$(tail -n +"$((mark + 1))" "$LIVE_LOG")"
    if grep -a -q -E -- "$ok" <<<"$new"; then
      return 0
    fi
    if grep -a -q -i -E 'Enter PIN code|Request PIN code|Enter passkey|Request passkey|Confirm passkey|Request confirmation' <<<"$new"; then
      die "the receiver asked for a PIN or a passkey. This script cannot answer it. Pair it by hand with bluetoothctl on the UB500, then run status"
    fi
    if grep -a -q -E -- "$bad" <<<"$new"; then
      die "'${cmd%% *}' failed (run again, with the receiver in pairing mode)"
    fi
    sleep 0.2
  done
  die "'${cmd%% *}' got no answer in ${seconds} seconds"
}

plan_pair() {
  local mac="$1"
  cat <<EOF
bluetoothctl --timeout 150
select UB500
power on
pairable on
scan on
scan off
pair ${mac}
trust ${mac}
connect ${mac}
pairable off
EOF
}

plan_forget() {
  local mac="$1"
  cat <<EOF
bluetoothctl --timeout 20
select UB500
remove ${mac}
pairable off
EOF
}

cmd_status() {
  local hci="" override=0
  if [[ -n "$ADAPTER" ]]; then
    [[ "$ADAPTER" =~ ^hci[0-9]+$ ]] || die "--adapter must look like hci0"
    hci="$ADAPTER"
    override=1
  fi
  if [[ "$DRY" -eq 1 ]]; then
    printf 'status is read-only\n'
    return 0
  fi
  need_cmd busctl
  need_cmd python3
  if [[ -z "$hci" ]]; then
    hci="$(one_hci "$AUDIO_VID" "$AUDIO_PID" || true)"
    if [[ -z "$hci" ]]; then
      printf 'adapter: missing (USB %s:%s)\n' "$AUDIO_VID" "$AUDIO_PID"
      return 0
    fi
    hci_usb_ok "$hci" "$AUDIO_VID" "$AUDIO_PID" || die "refusing adapter that is not USB ${AUDIO_VID}:${AUDIO_PID}"
  fi
  python3 - "$hci" "$override" "${ROOT}/data/desk/config.json" "$AUDIO_VID" "$AUDIO_PID" <<'PY'
import json, re, subprocess, sys

hci, override, config_path, vid, pid = sys.argv[1:6]
mac_re = re.compile(r"^([0-9a-f]{2}:){5}[0-9a-f]{2}$", re.I)

def prop(path, iface, name):
    raw = subprocess.check_output(
        ["busctl", "--json=short", "get-property", "org.bluez", path, iface, name],
        text=True,
    )
    return json.loads(raw)["data"]

def field(value):
    if isinstance(value, dict) and "data" in value:
        return value["data"]
    return value

try:
    address = prop(f"/org/bluez/{hci}", "org.bluez.Adapter1", "Address")
    powered = prop(f"/org/bluez/{hci}", "org.bluez.Adapter1", "Powered")
    pairable = prop(f"/org/bluez/{hci}", "org.bluez.Adapter1", "Pairable")
except (OSError, subprocess.CalledProcessError, KeyError, json.JSONDecodeError):
    print(f"adapter: {hci} unreadable")
    raise SystemExit(0)

if override == "1":
    print(f"adapter: {hci} (override) address {address}")
else:
    print(f"adapter: {hci} USB {vid}:{pid} address {address}")
print(f"powered: {str(powered).lower()}")
print(f"pairable: {str(pairable).lower()}")

paired = []
try:
    raw = subprocess.check_output(
        ["busctl", "--json=short", "call", "org.bluez", "/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects"],
        text=True,
    )
    tree = json.loads(raw)["data"][0]
except (OSError, subprocess.CalledProcessError, KeyError, json.JSONDecodeError, IndexError):
    tree = {}
prefix = f"/org/bluez/{hci}/"
for path, ifaces in tree.items():
    if not str(path).startswith(prefix):
        continue
    dev = ifaces.get("org.bluez.Device1") or {}
    if field(dev.get("Paired")) is not True:
        continue
    addr = str(field(dev.get("Address")) or "")
    alias = str(field(dev.get("Alias")) or "")
    paired.append((addr.lower(), alias))
print("paired:")
if paired:
    for addr, alias in sorted(paired):
        print(f"  {addr} {alias}".rstrip())
else:
    print("  (none)")

receiver = ""
try:
    with open(config_path, encoding="utf-8") as handle:
        data = json.load(handle)
    candidate = data.get("receiver_mac")
    if isinstance(candidate, str) and mac_re.match(candidate):
        receiver = candidate.lower()
except (OSError, json.JSONDecodeError):
    receiver = ""
if not receiver:
    raise SystemExit(0)
connected = None
for path, ifaces in tree.items():
    if not str(path).startswith(prefix):
        continue
    dev = ifaces.get("org.bluez.Device1") or {}
    addr = str(field(dev.get("Address")) or "").lower()
    if addr == receiver:
        connected = field(dev.get("Connected"))
        break
if connected is True:
    print(f"receiver {receiver}: connected")
elif connected is False:
    print(f"receiver {receiver}: disconnected")
else:
    print(f"receiver {receiver}: not paired")
PY
}

cmd_pair() {
  local mac start seen
  [[ "$#" -eq 1 ]] || die "usage: setup_desk_audio.sh pair aa:bb:cc:dd:ee:ff"
  mac="$(norm_mac "$1")"
  if [[ "$DRY" -eq 1 ]]; then
    plan_pair "$mac"
    return 0
  fi
  begin_live
  confirm_selected "$LIVE_ADDR"
  bt_send "power on"
  bt_send "pairable on"
  (
    sleep 60
    while true; do
      busctl set-property org.bluez "/org/bluez/${LIVE_HCI}" org.bluez.Adapter1 Pairable b false >/dev/null 2>&1 || true
      sleep 0.25
    done
  ) &
  WATCH_PID=$!
  bt_send "scan on"
  start=$SECONDS
  seen=0
  while (( SECONDS - start < 60 )); do
    if mac_visible "$mac"; then
      seen=1
      break
    fi
    sleep 0.5
  done
  bt_send "scan off"
  busctl call org.bluez "/org/bluez/${LIVE_HCI}" org.bluez.Adapter1 StopDiscovery >/dev/null 2>&1 || true
  [[ "$seen" -eq 1 ]] || die "receiver ${mac} was not heard on the UB500 in 60 seconds. Put it in pairing mode and run again"
  bt_step "pair ${mac}" 'Pairing successful|AlreadyExists' 'Failed to pair' 30
  bt_step "trust ${mac}" 'trust succeeded|Trusted: yes' 'Failed to trust|not available' 10
  bt_step "connect ${mac}" 'Connection successful|Connected: yes|AlreadyConnected' 'Failed to connect' 20
  bt_send "pairable off"
  bt_send "quit"
  wait "$BT_PID" || true
  if ! python3 - "$LIVE_HCI" "$mac" <<'PY'
import json, subprocess, sys
hci, mac = sys.argv[1], sys.argv[2].upper()
raw = subprocess.check_output(
    ["busctl", "--json=short", "call", "org.bluez", "/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects"],
    text=True,
)
tree = json.loads(raw)["data"][0]
prefix = f"/org/bluez/{hci}/"
for path, ifaces in tree.items():
    if not str(path).startswith(prefix):
        continue
    dev = ifaces.get("org.bluez.Device1") or {}
    addr = dev.get("Address") or {}
    if isinstance(addr, dict):
        addr = addr.get("data")
    connected = dev.get("Connected") or {}
    if isinstance(connected, dict):
        connected = connected.get("data")
    if str(addr).upper() == mac and connected is True:
        raise SystemExit(0)
raise SystemExit(1)
PY
  then
    die "receiver ${mac} is not connected on the UB500"
  fi
  local mac_us sink
  mac_us="${mac^^}"
  mac_us="${mac_us//:/_}"
  sink="bluez_output.${mac_us}"
  if command -v wpctl >/dev/null 2>&1; then
    wpctl status | grep -F -e "$sink" -e "$mac_us" || true
  fi
  printf 'receiver %s sink %s\n' "$mac" "$sink"
}

cmd_forget() {
  local mac
  [[ "$#" -eq 1 ]] || die "usage: setup_desk_audio.sh forget aa:bb:cc:dd:ee:ff"
  mac="$(norm_mac "$1")"
  if [[ "$DRY" -eq 1 ]]; then
    plan_forget "$mac"
    return 0
  fi
  begin_live
  confirm_selected "$LIVE_ADDR"
  bt_send "remove ${mac}"
  bt_send "pairable off"
  bt_send "quit"
  wait "$BT_PID" || true
  if python3 - "$LIVE_HCI" "$mac" <<'PY'
import json, subprocess, sys
hci, mac = sys.argv[1], sys.argv[2].upper()
raw = subprocess.check_output(
    ["busctl", "--json=short", "call", "org.bluez", "/", "org.freedesktop.DBus.ObjectManager", "GetManagedObjects"],
    text=True,
)
tree = json.loads(raw)["data"][0]
prefix = f"/org/bluez/{hci}/"
for path, ifaces in tree.items():
    if not str(path).startswith(prefix):
        continue
    dev = ifaces.get("org.bluez.Device1") or {}
    addr = dev.get("Address") or {}
    paired = dev.get("Paired") or {}
    if isinstance(addr, dict):
        addr = addr.get("data")
    if isinstance(paired, dict):
        paired = paired.get("data")
    if str(addr).upper() == mac and paired is True:
        raise SystemExit(1)
raise SystemExit(0)
PY
  then
    die "receiver ${mac} is still paired on the UB500"
  fi
  log "removed ${mac} from the UB500"
}

main() {
  local cmd=""
  local -a rest=()
  while [[ "$#" -gt 0 ]]; do
    case "$1" in
      --dry-run)
        DRY=1
        shift
        ;;
      --adapter)
        [[ "$#" -ge 2 ]] || die "--adapter needs an hci name"
        ADAPTER="$2"
        shift 2
        ;;
      -h | --help | help)
        usage
        exit 0
        ;;
      --)
        shift
        rest+=("$@")
        break
        ;;
      -*)
        die "unknown option: $1"
        ;;
      *)
        if [[ -z "$cmd" ]]; then
          cmd="$1"
        else
          rest+=("$1")
        fi
        shift
        ;;
    esac
  done
  if [[ -n "$ADAPTER" && "$cmd" != "status" ]]; then
    die "--adapter is only for status"
  fi
  case "$cmd" in
    status) cmd_status "${rest[@]}" ;;
    pair) cmd_pair "${rest[@]}" ;;
    forget) cmd_forget "${rest[@]}" ;;
    "")
      usage >&2
      exit 1
      ;;
    *)
      usage >&2
      exit 1
      ;;
  esac
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  main "$@"
fi
