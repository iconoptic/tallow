#!/usr/bin/env bash
# Turn hermes-1 (the annex laptop, Fedora) into an always-on hardware monitor.
# Run it ON hermes-1, as root, from a copy of this file that sits next to
# agent_stats.py (scp both; the laptop has no checkout):
#
#   scp tools/setup_hermes1_monitor.sh tools/agent_stats.py hermes-1:
#   sudo ./setup_hermes1_monitor.sh install --sampler-user hermes
#
# What `install` does:
#   - creates the unprivileged `monitor` user: locked password, no sudo, no groups.
#   - boots to multi-user.target, so no display manager starts. The old default
#     target is saved and `uninstall` restores it. The display manager stays
#     enabled, so `systemctl isolate graphical.target` still brings it up.
#   - getty@tty1 autologins `monitor`. Its login shell execs the monitor on
#     tty1: `agent_stats.py --laptop`, restarted two seconds after it exits.
#     tty2..6 stay ordinary logins.
#   - tallow-annex-sampler.service runs `agent_stats.py --annex-emit` as the
#     account that runs the annex (`--sampler-user`, default hermes). It only
#     reads: the cgroups of annex-{llm,aux,sdr}.service, /proc, amdgpu sysfs,
#     and the tail of ~/annex/log/*.log (token counts; no text is kept). It
#     opens no socket, holds no API key, and cannot make an inet
#     socket (AF_UNIX only, IPAddressDeny=any).
#     It rewrites /run/tallow-annex/sample.json once a second, mode 0644. The
#     monitor user only reads that file; it cannot reach the annex sockets, the
#     keys, or hermes' home.
#   - the laptop stays awake: logind ignores the lid and idle, and the monitor
#     turns off console blanking.
#   - with --panel-key '<ssh-ed25519 ...>', the panel host may read the same
#     sample over ssh as `monitor`, only from 192.168.86.3 (--panel-from to
#     change). That key can run only /usr/local/libexec/tallow-annex-stream
#     (no shell, pty, or forwarding).
#
# For the panel host, create the key there:
#   ssh-keygen -t ed25519 -N '' -f ~/.config/tallow/annex/id_ed25519
#   echo monitor@192.168.86.51 > ~/.config/tallow/annex/target
#   ssh-keyscan -t ed25519 192.168.86.51 > ~/.config/tallow/annex/known_hosts
# then pass the .pub text here as --panel-key. Check the scanned fingerprint
# against hermes-1's /etc/ssh/ssh_host_ed25519_key.pub before trusting it.
#
# The Linux console has no eighth-block glyphs; agent_stats.py draws with
# shades and half blocks when TERM=linux. For a bigger font set FONT= in
# /etc/vconsole.conf (for example ter-v20b, package terminus-fonts-console).
#
# Usage (root):
#   setup_hermes1_monitor.sh install [--sampler-user hermes] [--panel-key KEY] [--keep-lid]
#   setup_hermes1_monitor.sh status
#   setup_hermes1_monitor.sh uninstall            # keeps the monitor user and its home
#
# Written 2026-12-01 and not run on hermes-1. The services it samples are staged in ~/Projects/hermes/annex.
set -euo pipefail

MON=monitor
LIB=/usr/local/lib/tallow-annex
LIBEXEC=/usr/local/libexec
STATE=/var/lib/tallow-annex
UNIT=/etc/systemd/system/tallow-annex-sampler.service
GETTY=/etc/systemd/system/getty@tty1.service.d/tallow-annex.conf
LOGIND=/etc/systemd/logind.conf.d/tallow-annex.conf
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

die() { echo "setup_hermes1_monitor: $*" >&2; exit 1; }
need_root() { [ "$(id -u)" -eq 0 ] || die "run as root (sudo)"; }

install_all() {
  local sampler=hermes panel_key="" panel_from=192.168.86.3 keep_lid=0
  while [ $# -gt 0 ]; do
    case "$1" in
      --sampler-user) sampler="${2:?--sampler-user needs a name}"; shift 2 ;;
      --panel-key) panel_key="${2:?--panel-key needs the key text}"; shift 2 ;;
      --panel-from) panel_from="${2:?--panel-from needs an address}"; shift 2 ;;
      --keep-lid) keep_lid=1; shift ;;
      *) die "unknown option: $1" ;;
    esac
  done
  need_root
  id "$sampler" >/dev/null 2>&1 || die "no such user: $sampler"
  [ "$sampler" != "$MON" ] || die "the sampler user must not be $MON; $MON must stay unable to read the annex"
  [ -d "/home/$sampler/annex/log" ] || die "/home/$sampler/annex/log is missing: is the annex installed for $sampler?"
  [ -f "$HERE/agent_stats.py" ] || die "agent_stats.py must sit next to this script"
  command -v python3 >/dev/null || die "python3 is missing"
  if [ -n "$panel_key" ]; then
    case "$panel_key" in ssh-ed25519\ *) ;; *) die "--panel-key must be an ssh-ed25519 public key" ;; esac
    case "$panel_key" in *$'\n'*|*\"*) die "--panel-key must be one line without quotes" ;; esac
    case "$panel_from" in *[!0-9a-fA-F.:/]*) die "--panel-from must be an address or CIDR" ;; esac
  fi

  # monitor user: locked password, no groups.
  if ! id "$MON" >/dev/null 2>&1; then
    useradd --create-home --shell /bin/bash --comment "tallow annex monitor" "$MON"
  fi
  passwd -l "$MON" >/dev/null

  install -d -m 0755 "$LIB" "$LIBEXEC" "$STATE"
  install -m 0644 "$HERE/agent_stats.py" "$LIB/agent_stats.py"

  cat >"$LIBEXEC/tallow-annex-monitor" <<EOF
#!/bin/sh
# tty1 only. setterm keeps the console from blanking; the loop restarts the monitor.
setterm --blank 0 --powerdown 0 --cursor off 2>/dev/null || true
while :; do
  python3 $LIB/agent_stats.py --laptop
  sleep 2
done
EOF
  chmod 0755 "$LIBEXEC/tallow-annex-monitor"

  cat >"$LIBEXEC/tallow-annex-stream" <<'EOF'
#!/bin/sh
# The panel host's forced command: the sampler's newest line, once a second.
while :; do
  cat /run/tallow-annex/sample.json 2>/dev/null || true
  sleep 1
done
EOF
  chmod 0755 "$LIBEXEC/tallow-annex-stream"

  # Login shell: start the monitor on tty1 and nowhere else.
  local prof="/home/$MON/.bash_profile"
  cat >"$prof" <<EOF
if [ "\$(tty)" = /dev/tty1 ]; then
  exec $LIBEXEC/tallow-annex-monitor
fi
EOF
  chown "$MON:$MON" "$prof"; chmod 0644 "$prof"

  if [ -n "$panel_key" ]; then
    install -d -m 0700 -o "$MON" -g "$MON" "/home/$MON/.ssh"
    printf 'restrict,from="%s",command="%s/tallow-annex-stream" %s\n' "$panel_from" "$LIBEXEC" "$panel_key" \
      >"/home/$MON/.ssh/authorized_keys"
    chown "$MON:$MON" "/home/$MON/.ssh/authorized_keys"; chmod 0600 "/home/$MON/.ssh/authorized_keys"
  fi

  # The sampler is read-only and offline. hermes' home is read-only to it, which is
  # enough for ~/annex/log; nothing else under it is opened.
  cat >"$UNIT" <<EOF
[Unit]
Description=tallow annex hardware sampler (hermes-1)

[Service]
User=$sampler
RuntimeDirectory=tallow-annex
RuntimeDirectoryMode=0755
UMask=0022
ExecStart=/usr/bin/python3 -I $LIB/agent_stats.py --annex-emit /run/tallow-annex/sample.json
Restart=always
RestartSec=3
NoNewPrivileges=yes
CapabilityBoundingSet=
IPAddressDeny=any
PrivateTmp=yes
ProtectSystem=strict
ProtectHome=read-only
ProtectKernelModules=yes
ProtectKernelTunables=yes
ProtectClock=yes
RestrictAddressFamilies=AF_UNIX
RestrictNamespaces=yes
LockPersonality=yes
MemoryDenyWriteExecute=yes
SystemCallFilter=@system-service
MemoryMax=256M

[Install]
WantedBy=multi-user.target
EOF

  # No display manager: boot to the text target and autologin tty1.
  [ -f "$STATE/prev-target" ] || systemctl get-default >"$STATE/prev-target"
  systemctl set-default multi-user.target
  install -d -m 0755 "$(dirname "$GETTY")"
  cat >"$GETTY" <<EOF
[Service]
ExecStart=
ExecStart=-/sbin/agetty -o '-p -f -- \\\\u' --noclear --autologin $MON %I \$TERM
EOF

  if [ "$keep_lid" -eq 0 ]; then
    install -d -m 0755 "$(dirname "$LOGIND")"
    cat >"$LOGIND" <<'EOF'
[Login]
HandleLidSwitch=ignore
HandleLidSwitchExternalPower=ignore
HandleLidSwitchDocked=ignore
IdleAction=ignore
EOF
  fi

  systemctl daemon-reload
  systemctl enable --now tallow-annex-sampler.service
  echo "installed. The next boot lands on tty1 as $MON with the monitor running."
  echo "To switch now (this stops the display manager and its session):"
  echo "  sudo systemctl isolate multi-user.target && sudo systemctl restart getty@tty1"
}

status_all() {
  echo "default target : $(systemctl get-default)"
  echo "monitor user   : $(id "$MON" 2>&1)"
  echo "tty1 autologin : $( [ -f "$GETTY" ] && grep -o -- '--autologin [a-z]*' "$GETTY" || echo absent )"
  echo "sampler        : $(systemctl is-active tallow-annex-sampler.service 2>&1)"
  if [ -f /run/tallow-annex/sample.json ]; then
    echo "sample age     : $(( $(date +%s) - $(stat -c %Y /run/tallow-annex/sample.json) )) s"
  else
    echo "sample         : none"
  fi
  echo "panel key      : $( [ -f "/home/$MON/.ssh/authorized_keys" ] && echo present || echo none )"
}

uninstall_all() {
  need_root
  systemctl disable --now tallow-annex-sampler.service 2>/dev/null || true
  rm -f "$UNIT" "$GETTY" "$LOGIND" "/home/$MON/.bash_profile" "/home/$MON/.ssh/authorized_keys"
  rm -rf "$LIB" "$LIBEXEC/tallow-annex-monitor" "$LIBEXEC/tallow-annex-stream"
  if [ -f "$STATE/prev-target" ]; then
    systemctl set-default "$(cat "$STATE/prev-target")"
    rm -f "$STATE/prev-target"
  fi
  systemctl daemon-reload
  echo "removed. The $MON user and its home are left in place."
}

case "${1:-}" in
  install) shift; install_all "$@" ;;
  status) status_all ;;
  uninstall) uninstall_all ;;
  *) sed -n '2,46p' "${BASH_SOURCE[0]}"; exit 2 ;;
esac
