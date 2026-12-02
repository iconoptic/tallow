#!/usr/bin/env bash
# Push filament through the Ender 3 nozzle until you stop it.
#
# Nothing on this printer can see whether plastic is leaving the nozzle.
# Watch the nozzle. Press Ctrl-C when a strand comes out. Each chunk is
# short, so Ctrl-C finishes the current move and then turns the heater off.
#
# If the extruder clicks, or the filament stops moving at the drive gear,
# press Ctrl-C. More extrusion then only grinds a flat into the filament,
# and a flat will not feed.
#
# Usage:
#   tools/clear_nozzle.sh
#   tools/clear_nozzle.sh --temp 210 --speed 2 --chunk 20 --max 2000
#
# --max is millimetres, then the heater turns off. 0 means no length cap.
# Reads printer/ender3/host.env (PRINTER_ENV overrides that path).

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ENV_FILE="${PRINTER_ENV:-$ROOT/printer/ender3/host.env}"

usage() {
  sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
}

if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
  usage
  exit 0
fi

if [[ ! -f "$ENV_FILE" ]]; then
  echo "tools/clear_nozzle.sh: no env file at ${ENV_FILE}" >&2
  exit 2
fi
# shellcheck disable=SC1090
source "$ENV_FILE"
if [[ -z "${PRINTER_ADDR:-}" ]]; then
  echo "tools/clear_nozzle.sh: empty in ${ENV_FILE}: PRINTER_ADDR" >&2
  exit 2
fi

TEMP=210
SPEED=2
CHUNK=20
MAX=2000

while [[ $# -gt 0 ]]; do
  case "$1" in
    --temp) TEMP="${2:-}"; shift 2 ;;
    --speed) SPEED="${2:-}"; shift 2 ;;
    --chunk) CHUNK="${2:-}"; shift 2 ;;
    --max) MAX="${2:-}"; shift 2 ;;
    *)
      echo "tools/clear_nozzle.sh: unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

# Chunk stays under the printer's max_extrude_only_distance of 100 mm.
eval "$(python3 - "$TEMP" "$SPEED" "$CHUNK" "$MAX" <<'PY'
import sys
def num(raw, lo, hi, name, integer=False):
    try:
        value = float(raw)
    except ValueError:
        print(f"echo 'tools/clear_nozzle.sh: {name} is not a number' >&2; exit 2", file=sys.stdout)
        raise SystemExit
    if value != value or value < lo or value > hi:
        print(f"echo 'tools/clear_nozzle.sh: {name} must be {lo:g} to {hi:g}' >&2; exit 2")
        raise SystemExit
    if integer and value != int(value):
        print(f"echo 'tools/clear_nozzle.sh: {name} must be a whole number' >&2; exit 2")
        raise SystemExit
    return value
temp, speed, chunk, limit = sys.argv[1:5]
try:
    temp = num(temp, 170, 250, "temp")
    speed = num(speed, 0.5, 5, "speed")
    chunk = num(chunk, 5, 90, "chunk")
    limit = num(limit, 0, 20000, "max", integer=True)
except SystemExit:
    raise
feed = int(speed * 60)
print(f"TEMP={temp}")
print(f"SPEED={speed}")
print(f"CHUNK={chunk}")
print(f"MAX={int(limit)}")
print(f"FEED={feed}")
PY
)"

BASE="http://${PRINTER_ADDR}:7125"

gcode() {
  python3 -c 'import json,sys; print(json.dumps({"script": sys.stdin.read()}))' <<<"$1" \
    | curl -fsS --max-time 60 -X POST -H 'Content-Type: application/json' --data-binary @- \
      "${BASE}/printer/gcode/script" >/dev/null
}

# One number from a printer object query. $1 is a python expression over `st`.
query() {
  local body
  if ! body="$(curl -fsS --max-time 8 "${BASE}/printer/objects/query?print_stats&webhooks&toolhead&extruder")"; then
    echo "tools/clear_nozzle.sh: printer query failed" >&2
    return 1
  fi
  printf '%s' "$body" | python3 -c 'import json,sys
st = json.load(sys.stdin)["result"]["status"]
print('"$1"')'
}

stop=0
heated=0
trap 'stop=1' INT TERM

finish() {
  trap - INT TERM
  if [[ "$heated" -eq 1 ]]; then
    gcode $'M83\nG1 E-3 F1800\nM104 S0\nM107' || true
    echo "tools/clear_nozzle.sh: heater off" >&2
  fi
}
trap finish EXIT

state="$(query 'st["print_stats"]["state"]')"
hooks="$(query 'st["webhooks"]["state"]')"
if [[ "$hooks" != "ready" ]]; then
  echo "tools/clear_nozzle.sh: klipper is ${hooks}, not ready" >&2
  exit 1
fi
case "$state" in
  standby|complete|cancelled) ;;
  *)
    echo "tools/clear_nozzle.sh: print_stats.state=${state}; refusing" >&2
    exit 1
    ;;
esac

homed="$(query 'st["toolhead"]["homed_axes"]')"
z_now="$(query 'st["toolhead"]["position"][2]')"
echo "tools/clear_nozzle.sh: heating to ${TEMP} C, ${SPEED} mm/s, ${CHUNK} mm at a time. Ctrl-C when a strand appears." >&2

gcode "M220 S100
M221 S100
M107
M104 S${TEMP}"
heated=1

if [[ "$homed" == *z* ]]; then
  python3 -c 'import sys; sys.exit(0 if float(sys.argv[1]) < 35 else 1)' "$z_now" \
    && gcode $'G90\nG1 Z40 F600'
fi

gcode "M109 S${TEMP}
M83"

pushed=0
while [[ "$stop" -eq 0 ]]; do
  if python3 -c 'import sys; sys.exit(0 if float(sys.argv[1]) > 0 and float(sys.argv[2]) >= float(sys.argv[1]) else 1)' "$MAX" "$pushed"; then
    echo "tools/clear_nozzle.sh: reached ${MAX} mm" >&2
    break
  fi
  before="$(query 'st["toolhead"]["position"][3]')"
  gcode "G1 E${CHUNK} F${FEED}"
  budget="$(python3 -c 'import math,sys; print(int(math.ceil(float(sys.argv[1]) / float(sys.argv[2])) + 15))' "$CHUNK" "$SPEED")"
  deadline=$((SECONDS + budget))
  want="$(python3 -c 'import sys; print(float(sys.argv[1]) + float(sys.argv[2]) - 0.4)' "$before" "$CHUNK")"
  while [[ "$stop" -eq 0 ]]; do
    now="$(query 'st["toolhead"]["position"][3]')"
    if python3 -c 'import sys; sys.exit(0 if float(sys.argv[1]) >= float(sys.argv[2]) else 1)' "$now" "$want"; then
      break
    fi
    if (( SECONDS > deadline )); then
      echo "tools/clear_nozzle.sh: extruder did not finish the chunk (at ${now}, wanted ${want})" >&2
      exit 1
    fi
    sleep 0.4
  done
  pushed="$(python3 -c 'import sys; print(float(sys.argv[1]) + float(sys.argv[2]))' "$pushed" "$CHUNK")"
  echo "tools/clear_nozzle.sh: ${pushed} mm" >&2
done
