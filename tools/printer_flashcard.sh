#!/usr/bin/env bash
# Make the one-time Marlin->Klipper flash card (U3) in a single command.
# ERASES the whole card: one 4 GiB FAT32 partition, 4096-byte clusters, holding
# only the newest Klipper .bin from data/printer/fw/.
#
# Safety: refuses a non-removable disk, a disk with a mounted partition other
# than its own, anything over 70 GB, and anything you do not retype.
#
# Usage:
#   lsblk -o NAME,SIZE,RM,TRAN,MODEL          # find the card, e.g. sdc
#   sudo tools/printer_flashcard.sh /dev/sdX [path/to/klipper.bin]
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
die() { printf '%s\n' "$*" >&2; exit 1; }

[[ "$(id -u)" -eq 0 ]] || die "Run with sudo."
dev="${1:-}"; [[ -b "$dev" ]] || die "Usage: sudo $0 /dev/sdX [klipper.bin]"
[[ "$dev" =~ ^/dev/(sd[a-z]+|mmcblk[0-9]+)$ ]] || die "Give the whole disk (/dev/sdX or /dev/mmcblkN), not a partition."
name="$(basename "$dev")"

bin="${2:-}"
if [[ -z "$bin" ]]; then
  bin="$(find "$ROOT/data/printer/fw" -name 'ender3-*.bin' -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -1 | cut -d' ' -f2-)"
fi
[[ -f "$bin" ]] || die "No firmware .bin found. Run tools/printer.sh fw-fetch first."
[[ "$(basename "$bin")" == ender3-*.bin ]] || die "Unexpected file name $(basename "$bin")."
size_kb=$(( $(stat -c %s "$bin") / 1024 ))
(( size_kb > 10 && size_kb < 60 )) || die "$bin is ${size_kb} KB; expected about 38 KB. Not flashing a wrong build."

rm_flag="$(cat "/sys/block/$name/removable")"
bytes="$(blockdev --getsize64 "$dev")"
(( bytes <= 70*1000*1000*1000 )) || die "$dev is over 70 GB. Not a flash card."
if [[ "$rm_flag" != "1" && "$name" != mmcblk* ]]; then
  die "$dev is not removable. Refusing."
fi
if lsblk -nro MOUNTPOINT "$dev" | grep -qE '^(/|/boot|/boot/efi|/home)$'; then
  die "$dev has a system mount. Refusing."
fi

lsblk -o NAME,SIZE,MODEL,TRAN,MOUNTPOINT "$dev"
printf 'ERASE %s and write %s? Retype the disk name (%s) to continue: ' "$dev" "$(basename "$bin")" "$name"
read -r answer
[[ "$answer" == "$name" ]] || die "Not confirmed."

umount "${dev}"?* 2>/dev/null || true
parted -s "$dev" mklabel msdos mkpart primary fat32 1MiB 4GiB
partprobe "$dev"; sleep 1
part="${dev}1"; [[ "$name" == mmcblk* ]] && part="${dev}p1"
mkfs.vfat -F 32 -s 8 -S 512 -n KLIPPER "$part"

mnt="$(mktemp -d)"
trap 'umount "$mnt" 2>/dev/null || true; rmdir "$mnt" 2>/dev/null || true' EXIT
mount "$part" "$mnt"
cp "$bin" "$mnt/"
sync
echo "Card holds:"; ls -l "$mnt"
[[ "$(ls -A "$mnt" | wc -l)" -eq 1 ]] || die "Card has more than one file."
echo "Done. Printer OFF + USB unplugged, card in, power on, wait 60 s (LCD stays blank)."
