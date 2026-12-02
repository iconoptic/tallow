#!/usr/bin/env bash
# Printer config for the Ender 3 on tallow-printer. This header is the source
# of truth.
#
# Usage:
#   tools/printer.sh validate [--stock] [cfg]   batch-check a config
#   tools/printer.sh push [--dry-run]           copy config to the Pi
#   tools/printer.sh pull [--dry-run] [--force] copy SAVE_CONFIG back
#   tools/printer.sh status           read-only check of the Pi
#   tools/printer.sh fw-fetch         copy the MCU build off the Pi
#
# host.env is printer/ender3/host.env. PRINTER_ENV points at a different file
# (the tests use a temp copy). Empty values are refused when a subcommand
# needs them. No secrets belong in that file.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ENV_FILE="${PRINTER_ENV:-$ROOT/printer/ender3/host.env}"
# Tests point these at temp trees. The defaults are the repo copies.
MANAGED_FILES=(printer.cfg macros.cfg mainsail.cfg)

usage() {
  sed -n '2,14p' "$0" | sed 's/^# \{0,1\}//'
}

if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
  usage
  exit 0
fi

if [[ ! -f "$ENV_FILE" ]]; then
  echo "tools/printer.sh: no env file at ${ENV_FILE}" >&2
  exit 2
fi
# shellcheck disable=SC1090
source "$ENV_FILE"

require() {
  local missing=() key
  for key in "$@"; do
    if [[ -z "${!key:-}" ]]; then
      missing+=("$key")
    fi
  done
  if ((${#missing[@]})); then
    echo "tools/printer.sh: empty in ${ENV_FILE}: ${missing[*]}" >&2
    exit 2
  fi
}

not_built() {
  echo "not built yet (task $1)" >&2
  exit 2
}

# True when a trusted_clients entry covers more than one host.
# 127.0.0.1 is the one bare address the plan allows without a prefix.
client_too_wide() {
  local entry="$1" prefix
  if [[ "$entry" == "127.0.0.1" ]]; then
    return 1
  fi
  if [[ "$entry" == *:* ]]; then
    if [[ "$entry" =~ /([0-9]+)$ ]]; then
      prefix="${BASH_REMATCH[1]}"
      if ((prefix < 128)); then
        return 0
      fi
    fi
    return 1
  fi
  if [[ "$entry" =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+/([0-9]+)$ ]]; then
    prefix="${BASH_REMATCH[1]}"
    if ((prefix != 32)); then
      return 0
    fi
    return 1
  fi
  if [[ "$entry" =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    return 1
  fi
  return 0
}

set_env() {
  local key="$1" value="$2" tmp found=0 line
  [[ -n "$value" ]] || return 0
  tmp="$(mktemp)"
  while IFS= read -r line || [[ -n "$line" ]]; do
    if [[ "$line" == "${key}="* ]]; then
      printf '%s=%s\n' "$key" "$value"
      found=1
    else
      printf '%s\n' "$line"
    fi
  done <"$ENV_FILE" >"$tmp"
  if [[ "$found" -eq 0 ]]; then
    printf '%s=%s\n' "$key" "$value" >>"$tmp"
  fi
  if cmp -s "$tmp" "$ENV_FILE"; then
    rm -f "$tmp"
    return 0
  fi
  mv "$tmp" "$ENV_FILE"
}

STATUS_FAIL=0

status_line() {
  printf '%-4s %s\n' "$1" "$2"
  if [[ "$1" == "FAIL" ]]; then
    STATUS_FAIL=1
  fi
}

status_ssh() {
  local err out
  err="$(mktemp)"
  # One session, read-only. nft list needs root on this image; the remote
  # reports that, and status_classify accepts the on-disk table when the
  # service is active.
  if ! out="$(
    ssh -o BatchMode=yes -o ConnectTimeout=10 \
      "${PRINTER_SSH_USER}@${PRINTER_ADDR}" bash -s 2>"$err" <<'EOF'
set -u
export LC_ALL=C
s=""
for s in klipper moonraker nginx nftables log2ram; do
  st="$(systemctl is-active "$s" 2>/dev/null || true)"
  printf 'SERVICE %s %s\n' "$s" "${st:-unknown}"
done
info="$(curl -s --max-time 5 http://127.0.0.1:7125/server/info || true)"
klippy="$(printf '%s' "$info" | sed -n 's/.*"klippy_state"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
printf 'KLIPPY %s\n' "${klippy:-missing}"
if [[ -d "${HOME}/klipper/.git" ]]; then
  desc="$(git -C "${HOME}/klipper" describe --tags --always 2>/dev/null || true)"
  rev="$(git -C "${HOME}/klipper" rev-parse HEAD 2>/dev/null || true)"
  printf 'GIT_DESCRIBE %s\n' "${desc:-missing}"
  printf 'GIT_REV %s\n' "${rev:-missing}"
else
  printf 'GIT_DESCRIBE missing\n'
  printf 'GIT_REV missing\n'
fi
if [[ -d /dev/serial/by-id ]]; then
  found=0
  for p in /dev/serial/by-id/*; do
    [[ -e "$p" ]] || continue
    found=1
    printf 'SERIAL %s\n' "$(basename "$p")"
  done
  if [[ "$found" -eq 0 ]]; then
    printf 'SERIAL -\n'
  fi
else
  printf 'SERIAL -\n'
fi
th="$(vcgencmd get_throttled 2>/dev/null || true)"
printf 'THROTTLED %s\n' "${th:-missing}"
nft_bin=""
if [[ -x /usr/sbin/nft ]]; then
  nft_bin=/usr/sbin/nft
elif command -v nft >/dev/null 2>&1; then
  nft_bin="$(command -v nft)"
fi
if [[ -z "$nft_bin" ]]; then
  printf 'NFT missing\n'
else
  if "$nft_bin" list table inet tallow_printer >/dev/null 2>&1; then
    printf 'NFT live\n'
  else
    nft_err="$("$nft_bin" list table inet tallow_printer 2>&1 || true)"
    if [[ "$nft_err" == *"Operation not permitted"* ]]; then
      printf 'NFT eperm\n'
    else
      printf 'NFT missing\n'
    fi
  fi
fi
nft_file=no
if grep -q 'table inet tallow_printer' /etc/nftables.conf 2>/dev/null; then
  nft_file=yes
fi
if [[ -f /etc/nftables.d/tallow-printer.nft ]] && grep -q 'table inet tallow_printer' /etc/nftables.d/tallow-printer.nft; then
  nft_file=yes
fi
printf 'NFT_FILE %s\n' "$nft_file"
conf="${HOME}/printer_data/config/moonraker.conf"
if [[ ! -f "$conf" ]]; then
  printf 'TC_MISSING\n'
else
  tc_n=0
  while IFS= read -r ent || [[ -n "$ent" ]]; do
    [[ -z "$ent" ]] && continue
    printf 'TC %s\n' "$ent"
    tc_n=1
  done < <(awk '
    /^\[/ { ina = ($0 ~ /^\[authorization\][[:space:]]*$/) }
    ina && /^trusted_clients:[[:space:]]*$/ { tc = 1; next }
    ina && /^trusted_clients:[[:space:]]+/ {
      sub(/^trusted_clients:[[:space:]]+/, "")
      sub(/[[:space:]]+$/, "")
      if ($0 != "") print
      tc = 1
      next
    }
    tc && /^[[:space:]]/ {
      gsub(/^[[:space:]]+|[[:space:]]+$/, "")
      if ($0 != "") print
      next
    }
    tc { tc = 0 }
  ' "$conf")
  if [[ "$tc_n" -eq 0 ]]; then
    printf 'TC_MISSING\n'
  fi
fi
EOF
  )"; then
    cat "$err" >&2
    rm -f "$err"
    return 1
  fi
  rm -f "$err"
  printf '%s\n' "$out"
}

status_classify() {
  local line kind rest name state git_describe="" nft_state="" nft_file=""
  local -a serials=() ch340=()
  local -A services=()
  local tc_lines=0 entry
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ -z "$line" ]] && continue
    kind="${line%% *}"
    rest="${line#* }"
    case "$kind" in
      SERVICE)
        name="${rest%% *}"
        state="${rest#* }"
        services["$name"]="$state"
        if [[ "$name" == "log2ram" ]]; then
          if [[ "$state" == "active" ]]; then
            status_line ok "log2ram active"
          else
            status_line warn "log2ram ${state}"
          fi
        elif [[ "$state" == "active" ]]; then
          status_line ok "${name} active"
        else
          status_line FAIL "${name} ${state}"
        fi
        ;;
      KLIPPY)
        if [[ "$rest" == "missing" ]]; then
          status_line warn "klippy_state missing"
        else
          status_line ok "klippy_state ${rest}"
        fi
        ;;
      GIT_DESCRIBE)
        git_describe="$rest"
        ;;
      GIT_REV)
        if [[ "$rest" =~ ^[0-9a-f]{40}$ ]]; then
          if [[ -n "$git_describe" && "$git_describe" != "missing" ]]; then
            status_line ok "klipper ${git_describe} ${rest}"
          else
            status_line ok "klipper ${rest}"
          fi
          set_env KLIPPER_COMMIT "$rest"
        else
          status_line warn "klipper commit ${rest}"
        fi
        ;;
      THROTTLED)
        if [[ "$rest" == "throttled=0x0" ]]; then
          status_line ok "throttled 0x0"
        else
          status_line FAIL "throttled ${rest}"
        fi
        ;;
      NFT)
        nft_state="$rest"
        ;;
      NFT_FILE)
        nft_file="$rest"
        ;;
      SERIAL)
        if [[ "$rest" != "-" ]]; then
          serials+=("$rest")
        fi
        ;;
      TC)
        tc_lines=$((tc_lines + 1))
        if client_too_wide "$rest"; then
          status_line FAIL "trusted_clients ${rest}"
        else
          status_line ok "trusted_clients ${rest}"
        fi
        ;;
      TC_MISSING)
        tc_lines=$((tc_lines + 1))
        status_line FAIL "trusted_clients missing"
        ;;
      *)
        status_line warn "unparsed ${line}"
        ;;
    esac
  done <<<"$1"
  if [[ ${#serials[@]} -eq 0 ]]; then
    status_line warn "serial missing"
  else
    for entry in "${serials[@]}"; do
      status_line ok "serial ${entry}"
      if [[ "$entry" == usb-1a86_USB_Serial* ]]; then
        ch340+=("$entry")
      fi
    done
  fi
  if [[ ${#ch340[@]} -eq 1 ]]; then
    set_env PRINTER_SERIAL "/dev/serial/by-id/${ch340[0]}"
  elif [[ ${#ch340[@]} -gt 1 ]]; then
    status_line warn "serial more than one CH340; PRINTER_SERIAL not changed"
  fi
  if [[ "$nft_state" == "live" || ( "$nft_state" == "eperm" && "$nft_file" == "yes" && "${services[nftables]:-}" == "active" ) ]]; then
    status_line ok "nft table inet tallow_printer"
  else
    status_line FAIL "nft table inet tallow_printer missing"
  fi
  if [[ "$tc_lines" -eq 0 ]]; then
    status_line FAIL "trusted_clients missing"
  fi
}

status_cmd() {
  local remote code
  STATUS_FAIL=0
  if [[ "${PRINTER_STATUS_SKIP_HTTP:-}" != 1 ]]; then
    code="$(curl -s -o /dev/null -w '%{http_code}' --max-time 8 "http://${PRINTER_ADDR}/" || true)"
    if [[ "$code" == "200" ]]; then
      status_line ok "mainsail http 200"
    else
      status_line warn "mainsail http ${code:-000}"
    fi
  fi
  if [[ -n "${PRINTER_STATUS_FIXTURE:-}" ]]; then
    [[ -f "$PRINTER_STATUS_FIXTURE" ]] || {
      echo "tools/printer.sh: no status fixture at ${PRINTER_STATUS_FIXTURE}" >&2
      exit 2
    }
    remote="$(cat "$PRINTER_STATUS_FIXTURE")"
  elif ! remote="$(status_ssh)"; then
    status_line FAIL "ssh ${PRINTER_SSH_USER}@${PRINTER_ADDR}"
    exit 1
  fi
  status_classify "$remote"
  if [[ "$STATUS_FAIL" -ne 0 ]]; then
    exit 1
  fi
}

# Copy the MCU image off the Pi. The build itself is a separate step:
# make in ~/klipper, then this command. A bin of 60KB or more is the
# menuconfig failure the plan names, so it is not saved.
fw_fetch() {
  require PRINTER_SSH_USER PRINTER_ADDR KLIPPER_COMMIT
  local remote="${PRINTER_SSH_USER}@${PRINTER_ADDR}"
  local err meta rev size name dest stage when sums got line kind rest
  err="$(mktemp)"
  if ! meta="$(
    ssh -o BatchMode=yes -o ConnectTimeout=10 \
      "$remote" bash -s 2>"$err" <<'EOF'
set -eu
klipper="${HOME}/klipper"
if [[ ! -d "${klipper}/.git" ]]; then
  echo "tools/printer.sh: no ${klipper} checkout" >&2
  exit 1
fi
rev="$(git -C "$klipper" rev-parse HEAD)"
printf 'REV %s\n' "$rev"
bin="${klipper}/out/klipper.bin"
dict="${klipper}/out/klipper.dict"
cfg="${klipper}/.config"
if [[ ! -f "$bin" || ! -f "$dict" || ! -f "$cfg" ]]; then
  echo "tools/printer.sh: missing out/klipper.bin, out/klipper.dict, or .config" >&2
  exit 1
fi
printf 'SIZE %s\n' "$(stat -c %s "$bin")"
EOF
  )"; then
    cat "$err" >&2
    rm -f "$err"
    exit 1
  fi
  rm -f "$err"

  rev=""
  size=""
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ -z "$line" ]] && continue
    kind="${line%% *}"
    rest="${line#* }"
    case "$kind" in
      REV) rev="$rest" ;;
      SIZE) size="$rest" ;;
      *)
        echo "tools/printer.sh: unexpected fw line: ${line}" >&2
        exit 1
        ;;
    esac
  done <<<"$meta"

  if [[ "$rev" != "$KLIPPER_COMMIT" ]]; then
    echo "tools/printer.sh: Pi klipper ${rev:-missing} != KLIPPER_COMMIT ${KLIPPER_COMMIT}" >&2
    exit 1
  fi
  if [[ ! "$size" =~ ^[0-9]+$ ]]; then
    echo "tools/printer.sh: bad klipper.bin size: ${size:-missing}" >&2
    exit 1
  fi
  if ((size >= 61440)); then
    echo "tools/printer.sh: klipper.bin is ${size} bytes (60KB or more); a menuconfig answer is wrong" >&2
    exit 1
  fi

  name="ender3-$(date +%Y%m%d-%H%M)"
  dest="${ROOT}/data/printer/fw/${name}"
  if [[ -e "$dest" ]]; then
    echo "tools/printer.sh: ${dest} already exists" >&2
    exit 1
  fi
  when="$(date '+%Y-%m-%d %H:%M:%S %z')"
  stage="$(mktemp -d)"
  if ! ssh -o BatchMode=yes -o ConnectTimeout=10 "$remote" \
    'tar -C "$HOME/klipper" -cf - out/klipper.bin out/klipper.dict .config' \
    | tar -C "$stage" -xf -; then
    rm -rf "$stage"
    echo "tools/printer.sh: copy from ${remote} failed" >&2
    exit 1
  fi
  if [[ ! -f "$stage/out/klipper.bin" || ! -f "$stage/out/klipper.dict" || ! -f "$stage/.config" ]]; then
    rm -rf "$stage"
    echo "tools/printer.sh: archive from ${remote} was incomplete" >&2
    exit 1
  fi
  got="$(stat -c %s "$stage/out/klipper.bin")"
  if [[ "$got" != "$size" ]]; then
    rm -rf "$stage"
    echo "tools/printer.sh: copied bin is ${got} bytes, Pi reported ${size}" >&2
    exit 1
  fi
  mkdir -p "$dest"
  mv "$stage/out/klipper.bin" "$dest/${name}.bin"
  mv "$stage/out/klipper.dict" "$dest/klipper.dict"
  mv "$stage/.config" "$dest/.config"
  rm -rf "$stage"
  sums="$(cd "$dest" && sha256sum "${name}.bin" klipper.dict .config)"
  cat >"$dest/BUILD.md" <<EOF
# ${name}

- Klipper commit: ${rev}
- Date: ${when}
- File: ${name}.bin
- Size: ${size} bytes

## sha256

${sums}
EOF
  printf '%s\n' "data/printer/fw/${name}/${name}.bin"
  printf '%s bytes\n' "$size"
}

config_dir() {
  printf '%s\n' "${PRINTER_CONFIG_DIR:-$ROOT/printer/ender3}"
}

data_dir() {
  printf '%s\n' "${PRINTER_DATA_DIR:-$ROOT/data/printer}"
}

# Newest fw/*/klipper.dict by mtime. Batch mode reads this instead of the MCU.
newest_dict() {
  local root="$1" line
  [[ -d "$root/fw" ]] || return 1
  line="$(find "$root/fw" -mindepth 2 -maxdepth 2 -type f -name klipper.dict -printf '%T@ %p\n' | sort -n | tail -n 1)"
  [[ -n "$line" ]] || return 1
  printf '%s\n' "${line#* }"
}

klippy_error_line() {
  local line="$1"
  [[ "$line" == *"Config error"* ]] && return 0
  [[ "$line" == *"Unknown"* ]] && return 0
  [[ "$line" == *"Option '"* ]] && return 0
  return 1
}

# Exit 0 only when klippy did. Print the lines that name a bad option.
review_klippy() {
  local log="$1" code="$2" label="$3" bad=0 line
  while IFS= read -r line || [[ -n "$line" ]]; do
    if klippy_error_line "$line"; then
      printf '%s\n' "$line"
      bad=1
    fi
  done <"$log"
  if [[ "$code" -ne 0 && "$bad" -eq 0 ]]; then
    tail -n 40 "$log"
    bad=1
  fi
  if [[ "$bad" -ne 0 ]]; then
    echo "tools/printer.sh: klippy rejected ${label} (exit ${code})" >&2
    return 1
  fi
  printf 'ok %s\n' "$label"
}

ensure_validate_image() {
  local image="tallow-klipper-validate:${KLIPPER_COMMIT:0:12}" ctx
  if podman image exists "$image"; then
    printf '%s\n' "$image"
    return 0
  fi
  echo "tools/printer.sh: building ${image}" >&2
  ctx="$(mktemp -d)"
  if ! podman build -f "${ROOT}/tools/klipper-validate.Dockerfile" \
    -t "$image" \
    --build-arg "KLIPPER_COMMIT=${KLIPPER_COMMIT}" \
    "$ctx" >&2; then
    rm -rf "$ctx"
    return 1
  fi
  rm -rf "$ctx"
  printf '%s\n' "$image"
}

# Batch mode ignores [mcu] serial, so the by-id path in the file is fine.
validate_cmd() {
  local stock=0 cfg_arg="" arg
  while [[ $# -gt 0 ]]; do
    arg="$1"
    shift
    case "$arg" in
      --stock) stock=1 ;;
      -*)
        echo "tools/printer.sh: unknown validate option: ${arg}" >&2
        exit 2
        ;;
      *)
        if [[ -n "$cfg_arg" ]]; then
          echo "tools/printer.sh: validate takes one config path" >&2
          exit 2
        fi
        cfg_arg="$arg"
        ;;
    esac
  done
  if [[ "$stock" -eq 1 && -n "$cfg_arg" ]]; then
    echo "tools/printer.sh: validate --stock does not take a config path" >&2
    exit 2
  fi
  if [[ ! "$KLIPPER_COMMIT" =~ ^[0-9a-f]{40}$ ]]; then
    echo "tools/printer.sh: KLIPPER_COMMIT must be 40 hex digits" >&2
    exit 2
  fi

  local dict mount="" inside label image log code review
  if ! dict="$(newest_dict "$(data_dir)")"; then
    echo "tools/printer.sh: no klipper.dict under $(data_dir)/fw" >&2
    exit 1
  fi
  if [[ "$stock" -eq 1 ]]; then
    inside="/opt/klipper/config/printer-creality-ender3pro-2020.cfg"
    label="printer-creality-ender3pro-2020.cfg"
  else
    local host_dir host_cfg
    if [[ -z "$cfg_arg" ]]; then
      host_dir="$(config_dir)"
      host_cfg="${host_dir}/printer.cfg"
    elif [[ -d "$cfg_arg" ]]; then
      host_dir="$cfg_arg"
      host_cfg="${host_dir}/printer.cfg"
    else
      host_dir="$(dirname "$cfg_arg")"
      host_cfg="$cfg_arg"
    fi
    if [[ ! -f "$host_cfg" ]]; then
      echo "tools/printer.sh: no config at ${host_cfg}" >&2
      exit 1
    fi
    mount="$(cd "$host_dir" && pwd)"
    inside="/cfg/$(basename "$host_cfg")"
    label="$(basename "$host_cfg")"
  fi
  if ! image="$(ensure_validate_image)"; then
    exit 1
  fi

  log="$(mktemp)"
  local script
  script="$(cat <<EOF
set -euo pipefail
cd /opt/klipper
printf 'G90\\nM104 S0\\nM140 S0\\n' > /tmp/test.gcode
python klippy/klippy.py ${inside} -i /tmp/test.gcode -o /tmp/test.serial -v -d /dict/klipper.dict
EOF
)"
  local -a run=(
    podman run --rm --network=none --security-opt label=disable
    -v "${dict}:/dict/klipper.dict:ro"
  )
  if [[ -n "$mount" ]]; then
    run+=(-v "${mount}:/cfg:ro")
  fi
  run+=("$image" bash -c "$script")
  set +e
  "${run[@]}" >"$log" 2>&1
  code=$?
  review_klippy "$log" "$code" "$label"
  review=$?
  set -e
  rm -f "$log"
  return "$review"
}

sha256_file() {
  sha256sum "$1" | awk 'NR==1 { print $1 }'
}

synced_hash() {
  local file="$1" synced="$2" hash name
  [[ -f "$synced" ]] || return 1
  while read -r hash name || [[ -n "${hash:-}" ]]; do
    [[ -z "${hash:-}" || "$hash" == \#* ]] && continue
    if [[ "$(basename "$name")" == "$file" ]]; then
      printf '%s\n' "$hash"
      return 0
    fi
  done <"$synced"
  return 1
}

write_synced() {
  local dir="$1" tmp file
  tmp="$(mktemp)"
  for file in "${MANAGED_FILES[@]}"; do
    if [[ -f "$dir/$file" ]]; then
      (cd "$dir" && sha256sum "$file") >>"$tmp"
    fi
  done
  mv "$tmp" "$dir/.synced"
}

# Refuse a pull that would cover local edits. 0 means the tree matches .synced.
pull_blocked() {
  local dir="$1" root rel file got want dirty=0
  root="$(git -C "$dir" rev-parse --show-toplevel 2>/dev/null || true)"
  if [[ -z "$root" ]]; then
    echo "tools/printer.sh: ${dir} is not a git checkout" >&2
    return 1
  fi
  for file in "${MANAGED_FILES[@]}"; do
    rel="$(realpath --relative-to="$root" "$dir/$file")"
    if [[ -n "$(git -C "$root" status --porcelain -- "$rel")" ]]; then
      echo "tools/printer.sh: uncommitted changes in ${rel}" >&2
      dirty=1
    fi
    if [[ -f "$dir/$file" ]]; then
      got="$(sha256_file "$dir/$file")"
      if ! want="$(synced_hash "$file" "$dir/.synced")" || [[ "$want" != "$got" ]]; then
        echo "tools/printer.sh: ${file} differs from .synced" >&2
        dirty=1
      fi
    fi
  done
  [[ "$dirty" -eq 0 ]]
}

ssh_pi() {
  ssh -o BatchMode=yes -o ConnectTimeout=10 \
    "${PRINTER_SSH_USER}@${PRINTER_ADDR}" "$@"
}

remote_names() {
  ssh_pi bash -s <<'EOF'
set -euo pipefail
cd "${HOME}/printer_data/config"
for f in printer.cfg macros.cfg mainsail.cfg; do
  if [[ -f "$f" ]]; then
    printf '%s\n' "$f"
  fi
done
EOF
}

fetch_remote_config() {
  local stage="$1" code
  set +e
  ssh_pi bash -s <<'EOF' | tar -C "$stage" -xf -
set -euo pipefail
cd "${HOME}/printer_data/config"
files=()
for f in printer.cfg macros.cfg mainsail.cfg; do
  if [[ -f "$f" ]]; then
    files+=("$f")
  fi
done
if [[ ${#files[@]} -eq 0 ]]; then
  echo "tools/printer.sh: no managed config on the Pi" >&2
  exit 1
fi
tar -h -cf - "${files[@]}"
EOF
  code=$?
  set -e
  return "$code"
}

pi_hashes() {
  ssh_pi bash -s <<'EOF'
set -euo pipefail
cd "${HOME}/printer_data/config"
for f in printer.cfg macros.cfg mainsail.cfg; do
  if [[ -f "$f" ]]; then
    sha256sum "$f"
  fi
done
EOF
}

# 0 when every managed file on the Pi matches .synced. 2 when one does not.
pi_matches_synced() {
  local sums hash name file want
  local -A pi_hash=()
  if ! sums="$(pi_hashes)"; then
    echo "tools/printer.sh: could not read config hashes on the Pi" >&2
    return 1
  fi
  while read -r hash name || [[ -n "${hash:-}" ]]; do
    [[ -z "${hash:-}" ]] && continue
    pi_hash["$(basename "$name")"]="$hash"
  done <<<"$sums"
  for file in "${MANAGED_FILES[@]}"; do
    [[ -n "${pi_hash[$file]:-}" ]] || continue
    if ! want="$(synced_hash "$file" "$(config_dir)/.synced")" || [[ "$want" != "${pi_hash[$file]}" ]]; then
      return 2
    fi
  done
  return 0
}

query_print_state() {
  local body state url
  url="http://${PRINTER_ADDR}:7125/printer/objects/query?print_stats&webhooks"
  if ! body="$(curl -fsS --max-time 8 "$url")"; then
    echo "tools/printer.sh: print_stats query failed" >&2
    return 1
  fi
  if ! state="$(printf '%s' "$body" | python3 -c 'import json,sys
try:
    st = json.load(sys.stdin)["result"]["status"]
    try:
        print(st["print_stats"]["state"])
    except KeyError:
        # Klipper is down (error or shutdown), so it cannot be printing.
        if st["webhooks"]["state"] in ("error", "shutdown"):
            print("standby")
        else:
            sys.exit(1)
except Exception:
    sys.exit(1)
')"; then
    echo "tools/printer.sh: print_stats.state missing" >&2
    return 1
  fi
  case "$state" in
    standby|complete|cancelled|error)
      printf '%s\n' "$state"
      ;;
    *)
      echo "tools/printer.sh: print_stats.state=${state}; refusing" >&2
      return 1
      ;;
  esac
}

push_cmd() {
  local dry=0 arg file match
  local -a send=()
  while [[ $# -gt 0 ]]; do
    arg="$1"
    shift
    case "$arg" in
      --dry-run) dry=1 ;;
      *)
        echo "tools/printer.sh: unknown push option: ${arg}" >&2
        exit 2
        ;;
    esac
  done
  require KLIPPER_COMMIT
  if ! validate_cmd; then
    exit 1
  fi
  if ! query_print_state >/dev/null; then
    exit 1
  fi
  set +e
  pi_matches_synced
  match=$?
  set -e
  if [[ "$match" -eq 2 ]]; then
    echo "run tools/printer.sh pull first" >&2
    exit 1
  fi
  if [[ "$match" -ne 0 ]]; then
    exit 1
  fi
  for file in "${MANAGED_FILES[@]}"; do
    if [[ -f "$(config_dir)/$file" ]]; then
      send+=("$file")
    fi
  done
  if [[ ${#send[@]} -eq 0 ]]; then
    echo "tools/printer.sh: no managed config to push" >&2
    exit 1
  fi
  if [[ "$dry" -eq 1 ]]; then
    echo "dry-run push"
    for file in "${send[@]}"; do
      echo "would copy ${file} to ${PRINTER_SSH_USER}@${PRINTER_ADDR}:printer_data/config/${file}"
    done
    echo "In Mainsail, run FIRMWARE_RESTART when idle."
    return 0
  fi
  for file in "${send[@]}"; do
    scp -o BatchMode=yes -o ConnectTimeout=10 \
      "$(config_dir)/$file" \
      "${PRINTER_SSH_USER}@${PRINTER_ADDR}:printer_data/config/.${file}.tallow-push"
    ssh_pi bash -s -- "$file" <<'EOF'
set -euo pipefail
name="$1"
mv -- "${HOME}/printer_data/config/.${name}.tallow-push" "${HOME}/printer_data/config/${name}"
EOF
  done
  write_synced "$(config_dir)"
  echo "In Mainsail, run FIRMWARE_RESTART when idle."
}

pull_cmd() {
  local dry=0 force=0 arg names stage stamp archive file
  while [[ $# -gt 0 ]]; do
    arg="$1"
    shift
    case "$arg" in
      --dry-run) dry=1 ;;
      --force) force=1 ;;
      *)
        echo "tools/printer.sh: unknown pull option: ${arg}" >&2
        exit 2
        ;;
    esac
  done
  if [[ "$force" -eq 0 ]]; then
    pull_blocked "$(config_dir)" || exit 1
  fi
  if [[ "$dry" -eq 1 ]]; then
    if ! names="$(remote_names)"; then
      echo "tools/printer.sh: could not list config on the Pi" >&2
      exit 1
    fi
    if [[ -z "$names" ]]; then
      echo "tools/printer.sh: no managed config on the Pi" >&2
      exit 1
    fi
    echo "dry-run pull"
    printf '%s\n' "$names"
    return 0
  fi
  stage="$(mktemp -d)"
  if ! fetch_remote_config "$stage"; then
    rm -rf "$stage"
    echo "tools/printer.sh: could not read config on the Pi" >&2
    exit 1
  fi
  stamp="$(date +%Y%m%d-%H%M%S)"
  archive="$(data_dir)/pulled/${stamp}"
  if [[ -e "$archive" ]]; then
    archive="${archive}-$$"
  fi
  mkdir -p "$archive"
  for file in "${MANAGED_FILES[@]}"; do
    if [[ ! -f "$stage/$file" ]]; then
      continue
    fi
    cp -a "$stage/$file" "$archive/$file"
    cp -a "$stage/$file" "$(config_dir)/$file"
    printf 'pulled %s\n' "$file"
  done
  rm -rf "$stage"
  write_synced "$(config_dir)"
  printf '%s\n' "$archive"
}

cmd="${1:-}"
case "$cmd" in
  validate)
    require KLIPPER_COMMIT
    validate_cmd "${@:2}"
    ;;
  push)
    require PRINTER_SSH_USER PRINTER_ADDR
    push_cmd "${@:2}"
    ;;
  pull)
    require PRINTER_SSH_USER PRINTER_ADDR
    pull_cmd "${@:2}"
    ;;
  status)
    require PRINTER_SSH_USER PRINTER_ADDR
    status_cmd
    ;;
  fw-fetch)
    fw_fetch
    ;;
  *)
    usage >&2
    exit 2
    ;;
esac
