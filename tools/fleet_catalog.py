"""Identity records for tools/fleetd.sh. Opens no port and reads no key."""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path


def bluetooth_mac(mac: str) -> str:
    """Espressif assigns Bluetooth as the base MAC plus 2."""
    parts = [int(part, 16) for part in mac.split(":")]
    carry = 2
    for index in range(5, -1, -1):
        total = parts[index] + carry
        parts[index] = total % 256
        carry = total // 256
    return ":".join(f"{part:02x}" for part in parts)


def mesh_id(mac: str) -> str:
    """Little-endian word of MAC bytes 2 through 5."""
    parts = mac.split(":")
    return "".join(reversed(parts[2:6]))


def chip_name(text: str) -> str:
    """Catalog chip from esptool's chip line. ESP32-S3 before plain ESP32."""
    match = re.search(r"Detecting chip type\.\.\.\s*(\S+)", text)
    if match is None:
        match = re.search(r"Chip is\s+([A-Za-z0-9-]+)", text)
    if match is None:
        return ""
    token = match.group(1)
    if token.startswith("ESP32-S3"):
        return "esp32s3"
    if token.startswith("ESP32-S2"):
        return "esp32s2"
    if token.startswith("ESP32-C3"):
        return "esp32c3"
    if token.startswith("ESP32-C6"):
        return "esp32c6"
    if token.startswith("ESP32"):
        return "esp32"
    return token.lower()


def parse_identity(text: str) -> tuple[str, str, str]:
    """chip, wifi MAC, and flash manufacturer (0xNN) from esptool flash-id text."""
    chip = chip_name(text)
    macs = re.findall(r"MAC:\s*([0-9A-Fa-f]{2}(?::[0-9A-Fa-f]{2}){5})", text)
    if not chip or not macs:
        raise ValueError("esptool text has no chip and MAC")
    manufacturer = re.search(r"Manufacturer:\s*([0-9A-Fa-f]+)", text)
    flash_mfr = f"0x{int(manufacturer.group(1), 16):02x}" if manufacturer else ""
    return chip, macs[0].lower(), flash_mfr


def serial_mac(serial: str) -> str:
    """MAC from a USB serial, or empty.

    Espressif's USB-JTAG serial is the chip's base MAC. The CP2102 boards on
    this host all report ``0001``, which is not a MAC, so the path is all
    they expose.
    """
    text = serial.strip().lower()
    if re.fullmatch(r"(?:[0-9a-f]{2}:){5}[0-9a-f]{2}", text):
        return text
    return ""


def attachment_row(rows: list[dict], usb_path: str, serial: str) -> dict | None:
    """The chip on this cable.

    A USB serial that is a MAC is the chip. The board last recorded on that
    path is a different chip, so it does not answer. A serial that is not a
    MAC leaves the path's row.
    """
    mac = serial_mac(serial)
    if mac:
        for row in rows:
            if str(row.get("wifi_mac", "")).lower() == mac:
                return row
        return None
    if not usb_path:
        return None
    for row in rows:
        if str(row.get("usb_path", "")) == usb_path:
            return row
    return None


CAM_FIRST = 21
CAM_LAST = 49
# The same bounds as NODE_FIRST and NODE_LAST in tools/setup_iot_ap.sh.
RESERVED_FIRST = 20
RESERVED_LAST = 49
_RESERVATION_MAC = re.compile(r"^([0-9a-f]{2}:){5}[0-9a-f]{2}$")


def load_reservations(path: Path) -> dict[str, str]:
    """mac -> address. Only lines dnsmasq would keep: a MAC and 10.87.0.20-49."""
    found: dict[str, str] = {}
    try:
        text = path.read_text(encoding="utf-8")
    except OSError:
        return found
    for line in text.splitlines():
        parts = line.strip().split(",")
        if len(parts) != 2:
            continue
        mac = parts[0].strip().lower()
        address = parts[1].strip()
        if _RESERVATION_MAC.fullmatch(mac) and _reserved_address(address):
            found[mac] = address
    return found


def _reserved_address(address: str) -> bool:
    prefix = "10.87.0."
    if not address.startswith(prefix):
        return False
    last = address[len(prefix) :]
    if not last.isdigit() or (len(last) > 1 and last.startswith("0")):
        return False
    number = int(last)
    return RESERVED_FIRST <= number <= RESERVED_LAST


def cam_address(reservations: dict[str, str], mac: str) -> str:
    """This MAC's reservation, or the lowest free 10.87.0.21-49. Empty when full."""
    mac = mac.lower()
    if mac in reservations:
        return reservations[mac]
    taken = set(reservations.values())
    for last in range(CAM_FIRST, CAM_LAST + 1):
        address = f"10.87.0.{last}"
        if address not in taken:
            return address
    return ""


def cam_reserved_addresses(catalog_path: Path, reservations_path: Path) -> set[str]:
    """Addresses reserved for the Wi-Fi MAC of an esp32s3-cam catalog row."""
    reservations = load_reservations(reservations_path)
    found = set()
    for row in _load_catalog(catalog_path):
        if row.get("type") != "esp32s3-cam":
            continue
        address = reservations.get(str(row.get("wifi_mac", "")).lower())
        if address:
            found.add(address)
    return found


def _board_rows(path: Path) -> list[dict]:
    rows = []
    if not path.exists():
        return rows
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        parts = line.split("\t")
        if len(parts) < 4:
            continue
        rows.append(
            {
                "name": parts[0],
                "wifi_mac": parts[1],
                "chip": parts[2],
                "usb_path": parts[3],
            }
        )
    return rows


def _load_catalog(path: Path) -> list[dict]:
    rows = []
    if not path.exists():
        return rows
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            rows.append(json.loads(line))
    return rows


def _load_boards(path: Path) -> tuple[list[str], dict[str, str]]:
    header: list[str] = []
    notes: dict[str, str] = {}
    if not path.exists():
        return header, notes
    for line in path.read_text(encoding="utf-8").splitlines(keepends=True):
        if not line.strip() or line.startswith("#"):
            header.append(line if line.endswith("\n") else line + "\n")
            continue
        parts = line.rstrip("\n").split("\t")
        notes[parts[0]] = parts[4] if len(parts) > 4 else ""
    return header, notes


def _row_for(rows: list[dict], mac: str, chip: str) -> dict:
    for row in rows:
        recorded = str(row.get("wifi_mac", "")).lower()
        if recorded == mac:
            return row
    if chip == "esp32s3":
        unknown = [
            row
            for row in rows
            if row.get("type") == "esp32s3-cam"
            and str(row.get("wifi_mac", "")).lower() in ("", "unknown")
        ]
        if len(unknown) == 1:
            return unknown[0]
    names = {row["name"] for row in rows}
    if chip == "esp32":
        number = 0
        while f"node-{number}" in names:
            number += 1
        row = {
            "type": "esp32-mesh",
            "name": f"node-{number}",
            "push_ok": False,
            "flash_ok": True,
        }
    elif chip == "esp32s3":
        number = 0
        while f"toby-cam-{number}" in names:
            number += 1
        row = {
            "type": "esp32s3-cam",
            "name": f"toby-cam-{number}",
            "push_ok": False,
            "flash_ok": True,
        }
    else:
        number = 0
        while f"board-{number}" in names:
            number += 1
        row = {
            "type": "other",
            "name": f"board-{number}",
            "push_ok": False,
            "flash_ok": False,
        }
    rows.append(row)
    return row


def learn(
    catalog_path: Path,
    boards_path: Path,
    usb_path: str,
    mac: str,
    chip: str,
    flash_mfr: str,
    model: str,
    vid_pid: str,
) -> None:
    """Write one seen chip into the catalog and boards.tsv. Opens nothing."""
    mac = mac.lower()
    rows = _load_catalog(catalog_path)
    header, notes = _load_boards(boards_path)
    row = _row_for(rows, mac, chip)
    # A yielded board stays out of the station image. A later fleetd poll must
    # not turn it back into a Toby cam and flash over it.
    if row.get("external") is True:
        return
    for other in rows:
        if other is not row and other.get("usb_path") == usb_path:
            other["usb_path"] = ""
    if chip == "esp32":
        row["type"] = "esp32-mesh"
        row["mesh_id"] = mesh_id(mac)
        row["flash_ok"] = True
    elif chip == "esp32s3":
        row["type"] = "esp32s3-cam"
        row["flash_ok"] = True
    else:
        row["type"] = "other"
        row["flash_ok"] = False
    row["chip"] = chip
    row["usb_path"] = usb_path
    row["wifi_mac"] = mac
    row["bt_mac"] = bluetooth_mac(mac)
    row["push_ok"] = False
    if model:
        row["usb_uart"] = model
    if vid_pid and vid_pid != ":":
        row["usb_vid_pid"] = vid_pid
    if flash_mfr:
        row["flash_mfr"] = flash_mfr
    if row["name"] not in notes:
        if chip == "esp32":
            notes[row["name"]] = (
                f"mesh id {row['mesh_id']}, flash manufacturer {row.get('flash_mfr', '')}, learned by fleetd"
            )
        else:
            notes[row["name"]] = "learned by fleetd"
    catalog_path.write_text(
        "".join(json.dumps(item, separators=(",", ":")) + "\n" for item in rows),
        encoding="utf-8",
    )
    lines = list(header)
    if not lines:
        lines.append("# name\twifi_mac\tchip\tusb_path\tnotes\n")
    for item in rows:
        lines.append(
            "\t".join(
                (
                    item["name"],
                    item.get("wifi_mac", ""),
                    item.get("chip", ""),
                    item.get("usb_path", ""),
                    notes.get(item["name"], ""),
                )
            )
            + "\n"
        )
    boards_path.write_text("".join(lines), encoding="utf-8")


def _write_catalog(path: Path, rows: list[dict]) -> None:
    path.write_text(
        "".join(json.dumps(item, separators=(",", ":")) + "\n" for item in rows),
        encoding="utf-8",
    )


def is_external(catalog_path: Path, mac: str) -> bool:
    """True when this MAC was yielded. Opens nothing."""
    mac = mac.lower()
    for row in _load_catalog(catalog_path):
        if str(row.get("wifi_mac", "")).lower() == mac and row.get("external") is True:
            return True
    return False


def yield_mac(catalog_path: Path, boards_path: Path, mac: str) -> None:
    """Mark one MAC external. cam-flash refuses it, and learn leaves the row."""
    mac = mac.lower()
    if re.fullmatch(r"[0-9a-f]{2}(?::[0-9a-f]{2}){5}", mac) is None:
        raise ValueError("cam-yield needs a MAC, six hex bytes.")
    rows = _load_catalog(catalog_path)
    row = next((item for item in rows if str(item.get("wifi_mac", "")).lower() == mac), None)
    if row is None:
        tail = mac.replace(":", "")[-4:]
        row = {
            "type": "external",
            "name": f"yielded-{tail}",
            "push_ok": False,
            "flash_ok": False,
            "wifi_mac": mac,
            "external": True,
        }
        rows.append(row)
    else:
        row["type"] = "external"
        row["external"] = True
        row["flash_ok"] = False
        row["push_ok"] = False
    _write_catalog(catalog_path, rows)
    _set_board_note(boards_path, str(row["name"]), mac, "yielded. cam-flash refuses it.")
    print(f"Yielded {mac}.")


ROLES = {"toby": "toby-cam", "printer": "printer-cam"}


def _free_name(prefix: str, taken: set[str]) -> str:
    number = 0
    while f"{prefix}-{number}" in taken:
        number += 1
    return f"{prefix}-{number}"


def _rename_board(boards_path: Path, old: str, new: str, note: str) -> None:
    """Rename one boards.tsv row and replace its note. A missing row is left missing."""
    if not boards_path.exists():
        return
    out: list[str] = []
    for line in boards_path.read_text(encoding="utf-8").splitlines(keepends=True):
        parts = line.rstrip("\n").split("\t")
        if line.strip() and not line.startswith("#") and parts[0] == old:
            parts += [""] * (5 - len(parts))
            parts[0] = new
            parts[4] = note
            line = "\t".join(parts[:5]) + "\n"
        out.append(line if line.endswith("\n") else line + "\n")
    boards_path.write_text("".join(out), encoding="utf-8")


def role_mac(catalog_path: Path, boards_path: Path, mac: str, role: str) -> None:
    """Give a cataloged cam a role, and move it into that role's name series.

    The role says where the cam is, not what it runs. A `printer` cam is
    `printer-cam-N` and the panel puts it on the Printer page; `toby` is the
    default and removes the role. The chip must already be a cam row, so a MAC
    the catalog has not read is refused: run cam-flash or fleetd first.
    """
    mac = mac.lower()
    if re.fullmatch(r"[0-9a-f]{2}(?::[0-9a-f]{2}){5}", mac) is None:
        raise ValueError("cam-role needs a MAC, six hex bytes.")
    if role not in ROLES:
        raise ValueError(f"cam-role: the role is one of {', '.join(sorted(ROLES))}.")
    rows = _load_catalog(catalog_path)
    row = next((item for item in rows if str(item.get("wifi_mac", "")).lower() == mac), None)
    if row is None or row.get("type") != "esp32s3-cam":
        raise ValueError(f"{mac} is not a cam in the catalog. Flash or poll it first.")
    old = str(row["name"])
    prefix = ROLES[role]
    if not re.fullmatch(rf"{prefix}-[0-9]+", old):
        row["name"] = _free_name(prefix, {str(item["name"]) for item in rows})
    if role == "toby":
        row.pop("role", None)
    else:
        row["role"] = role
    _write_catalog(catalog_path, rows)
    note = f"{role} cam" if role != "toby" else "learned by fleetd"
    _rename_board(boards_path, old, str(row["name"]), note)
    print(f"{mac} is {row['name']} (role {role}).")


def _set_board_note(boards_path: Path, name: str, mac: str, note: str) -> None:
    lines: list[str] = []
    if boards_path.exists():
        lines = boards_path.read_text(encoding="utf-8").splitlines(keepends=True)
    found = False
    out: list[str] = []
    for line in lines:
        if not line.strip() or line.startswith("#"):
            out.append(line if line.endswith("\n") else line + "\n")
            continue
        parts = line.rstrip("\n").split("\t")
        if parts and parts[0] == name:
            chip = parts[2] if len(parts) > 2 else ""
            usb = parts[3] if len(parts) > 3 else ""
            out.append(f"{name}\t{mac}\t{chip}\t{usb}\t{note}\n")
            found = True
        else:
            out.append(line if line.endswith("\n") else line + "\n")
    if not found:
        if not out:
            out.append("# name\twifi_mac\tchip\tusb_path\tnotes\n")
        out.append(f"{name}\t{mac}\t\t\t{note}\n")
    boards_path.write_text("".join(out), encoding="utf-8")


def main(argv: list[str]) -> int:
    if len(argv) == 5 and argv[1] == "name":
        row = attachment_row(_board_rows(Path(argv[2])), argv[3], argv[4])
        mac = serial_mac(argv[4])
        # A MAC serial names the chip. A shared serial only names the path's last board.
        state = "verified" if mac else "unverified"
        print(f"{row['name'] if row else ''}\t{mac}\t{state if row else ''}")
        return 0
    if len(argv) == 5 and argv[1] == "lookup":
        row = attachment_row(_load_catalog(Path(argv[2])), argv[3], argv[4])
        if row:
            flag = "1" if row.get("flash_ok") else "0"
            print(
                f"{row.get('type', '')}\t{row['name']}\t{flag}\t{str(row.get('wifi_mac', '')).lower()}"
            )
        return 0
    if len(argv) == 4 and argv[1] == "is-external":
        return 0 if is_external(Path(argv[2]), argv[3]) else 1
    if len(argv) == 5 and argv[1] == "yield":
        try:
            yield_mac(Path(argv[2]), Path(argv[3]), argv[4])
        except ValueError as error:
            print(error, file=sys.stderr)
            return 1
        return 0
    if len(argv) == 6 and argv[1] == "role":
        try:
            role_mac(Path(argv[2]), Path(argv[3]), argv[4], argv[5])
        except ValueError as error:
            print(error, file=sys.stderr)
            return 1
        return 0
    if len(argv) == 5 and argv[1] == "is-cam-address":
        return 0 if argv[4] in cam_reserved_addresses(Path(argv[2]), Path(argv[3])) else 1
    if len(argv) == 5 and argv[1] == "has-reservation":
        found = load_reservations(Path(argv[2]))
        return 0 if found.get(argv[3].lower()) == argv[4] else 1
    if len(argv) == 4 and argv[1] == "cam-address":
        reservations = Path(argv[2])
        if reservations.exists() and not os.access(reservations, os.R_OK):
            print(f"cannot read {reservations}", file=sys.stderr)
            return 1
        address = cam_address(load_reservations(reservations), argv[3])
        if not address:
            print("no free cam address in 10.87.0.21-49", file=sys.stderr)
            return 1
        print(address)
        return 0
    if len(argv) == 3 and argv[1] == "mesh-id":
        mac = argv[2].lower()
        if re.fullmatch(r"([0-9a-f]{2}:){5}[0-9a-f]{2}", mac) is None:
            print("MAC must look like aa:bb:cc:dd:ee:ff", file=sys.stderr)
            return 1
        print(mesh_id(mac))
        return 0
    if len(argv) >= 2 and argv[1] == "parse":
        try:
            chip, mac, flash_mfr = parse_identity(sys.stdin.read())
        except ValueError as error:
            print(error, file=sys.stderr)
            return 1
        print(f"{chip}\t{mac}\t{flash_mfr}")
        return 0
    if len(argv) == 10 and argv[1] == "learn":
        learn(
            Path(argv[2]),
            Path(argv[3]),
            argv[4],
            argv[5],
            argv[6],
            argv[7],
            argv[8],
            argv[9],
        )
        return 0
    print(
        "usage: fleet_catalog.py parse | mesh-id MAC"
        " | name BOARDS PATH SERIAL | lookup CATALOG PATH SERIAL"
        " | learn CATALOG BOARDS PATH MAC CHIP MFR MODEL VID"
        " | yield CATALOG BOARDS MAC | is-external CATALOG MAC"
        " | cam-address RESERVATIONS MAC | has-reservation RESERVATIONS MAC ADDRESS"
        " | is-cam-address CATALOG RESERVATIONS ADDRESS",
        file=sys.stderr,
    )
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
