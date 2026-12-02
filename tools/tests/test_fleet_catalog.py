"""The one reservations parser. Opens no port and no socket."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import fleet_catalog  # noqa: E402


class Reservations(unittest.TestCase):
    def test_a_reservation_outside_twenty_to_forty_nine_is_dropped(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "reservations"
            path.write_text(
                "aa:bb:cc:dd:ee:01,10.87.0.60\n"
                "aa:bb:cc:dd:ee:02,10.87.0.19\n"
                "aa:bb:cc:dd:ee:03,10.87.0.20\n"
                "aa:bb:cc:dd:ee:04,10.87.0.49\n"
            )
            found = fleet_catalog.load_reservations(path)
            self.assertEqual(
                found,
                {
                    "aa:bb:cc:dd:ee:03": "10.87.0.20",
                    "aa:bb:cc:dd:ee:04": "10.87.0.49",
                },
            )

    def test_an_uppercase_mac_is_kept_lowercased(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "reservations"
            path.write_text("AA:BB:CC:DD:EE:05,10.87.0.21\n")
            self.assertEqual(
                fleet_catalog.load_reservations(path),
                {"aa:bb:cc:dd:ee:05": "10.87.0.21"},
            )

    def test_comments_blank_lines_and_three_field_lines_are_dropped(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "reservations"
            path.write_text(
                "\n# a comment\naa:bb:cc:dd:ee:06,10.87.0.22,extra\n"
                "aa:bb:cc:dd:ee:07,10.87.0.22\n"
            )
            self.assertEqual(
                fleet_catalog.load_reservations(path),
                {"aa:bb:cc:dd:ee:07": "10.87.0.22"},
            )

    def test_an_unreadable_file_is_empty(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(fleet_catalog.load_reservations(Path(tmp)), {})

    def test_cam_push_refuses_an_address_dnsmasq_would_ignore(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            catalog = Path(tmp) / "devices.jsonl"
            reservations = Path(tmp) / "reservations"
            catalog.write_text(
                json.dumps(
                    {
                        "type": "esp32s3-cam",
                        "name": "toby-cam-9",
                        "wifi_mac": "aa:bb:cc:dd:ee:09",
                    }
                )
                + "\n"
            )
            reservations.write_text("aa:bb:cc:dd:ee:09,10.87.0.60\n")
            allowed = fleet_catalog.cam_reserved_addresses(catalog, reservations)
            self.assertNotIn("10.87.0.60", allowed)

    def test_learn_leaves_an_external_row(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            catalog = Path(tmp) / "devices.jsonl"
            boards = Path(tmp) / "boards.tsv"
            row = {
                "type": "external",
                "name": "toby-cam-3",
                "push_ok": False,
                "flash_ok": False,
                "external": True,
                "chip": "esp32s3",
                "usb_path": "",
                "wifi_mac": "44:bd:8d:7c:20:c4",
            }
            catalog.write_text(json.dumps(row) + "\n")
            boards.write_text(
                "# name\twifi_mac\tchip\tusb_path\tnotes\n"
                "toby-cam-3\t44:bd:8d:7c:20:c4\tesp32s3\t\tyielded\n"
            )
            before = catalog.read_text()
            fleet_catalog.learn(
                catalog,
                boards,
                "5",
                "44:BD:8D:7C:20:C4",
                "esp32s3",
                "0x68",
                "USB_JTAG_serial_debug_unit",
                "303a:1001",
            )
            self.assertEqual(catalog.read_text(), before)
            saved = json.loads(catalog.read_text())
            self.assertIs(saved["external"], True)
            self.assertEqual(saved["type"], "external")
            self.assertIs(saved["flash_ok"], False)

    def test_yield_marks_an_existing_mac_and_learn_leaves_it(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            catalog = Path(tmp) / "devices.jsonl"
            boards = Path(tmp) / "boards.tsv"
            catalog.write_text(
                json.dumps(
                    {
                        "type": "esp32s3-cam",
                        "name": "toby-cam-3",
                        "push_ok": False,
                        "flash_ok": True,
                        "wifi_mac": "44:bd:8d:7c:20:c4",
                    }
                )
                + "\n"
            )
            boards.write_text(
                "# name\twifi_mac\tchip\tusb_path\tnotes\n"
                "toby-cam-3\t44:bd:8d:7c:20:c4\tesp32s3\t\tcam\n"
            )
            fleet_catalog.yield_mac(catalog, boards, "44:BD:8D:7C:20:C4")
            saved = json.loads(catalog.read_text())
            self.assertIs(saved["external"], True)
            self.assertEqual(saved["type"], "external")
            self.assertEqual(saved["name"], "toby-cam-3")
            self.assertIs(saved["flash_ok"], False)
            fleet_catalog.learn(
                catalog,
                boards,
                "5",
                "44:bd:8d:7c:20:c4",
                "esp32s3",
                "0x68",
                "USB_JTAG",
                "303a:1001",
            )
            again = json.loads(catalog.read_text())
            self.assertEqual(again["type"], "external")
            self.assertIs(again["external"], True)

    def test_a_printer_role_renames_the_cam_and_learn_keeps_the_name(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            catalog = Path(tmp) / "devices.jsonl"
            boards = Path(tmp) / "boards.tsv"
            rows = [
                {"type": "esp32s3-cam", "name": "toby-cam-0", "flash_ok": True, "wifi_mac": "44:bd:8d:7a:51:60"},
                {"type": "esp32s3-cam", "name": "toby-cam-1", "flash_ok": True, "wifi_mac": "44:bd:8d:7a:50:cc"},
            ]
            catalog.write_text("".join(json.dumps(row) + "\n" for row in rows))
            boards.write_text(
                "# name\twifi_mac\tchip\tusb_path\tnotes\n"
                "toby-cam-0\t44:bd:8d:7a:51:60\tesp32s3\t11\tMB0200 cam\n"
                "toby-cam-1\t44:bd:8d:7a:50:cc\tesp32s3\t\tlearned by fleetd\n"
            )
            fleet_catalog.role_mac(catalog, boards, "44:BD:8D:7A:51:60", "printer")
            saved = [json.loads(line) for line in catalog.read_text().splitlines()]
            self.assertEqual(saved[0]["name"], "printer-cam-0")
            self.assertEqual(saved[0]["role"], "printer")
            self.assertEqual(saved[1]["name"], "toby-cam-1")
            self.assertNotIn("role", saved[1])
            lines = boards.read_text().splitlines()
            self.assertEqual(lines[1], "printer-cam-0\t44:bd:8d:7a:51:60\tesp32s3\t11\tprinter cam")
            self.assertTrue(lines[2].startswith("toby-cam-1\t"))
            # A second call is a no-op on the name. fleetd's learn finds the row by MAC.
            fleet_catalog.role_mac(catalog, boards, "44:bd:8d:7a:51:60", "printer")
            fleet_catalog.learn(
                catalog, boards, "11", "44:bd:8d:7a:51:60", "esp32s3", "0x68", "USB_JTAG", "303a:1001"
            )
            again = [json.loads(line) for line in catalog.read_text().splitlines()]
            self.assertEqual([row["name"] for row in again], ["printer-cam-0", "toby-cam-1"])
            self.assertEqual(again[0]["role"], "printer")
            self.assertIn("printer-cam-0\t44:bd:8d:7a:51:60", boards.read_text())
            # Back to the default.
            fleet_catalog.role_mac(catalog, boards, "44:bd:8d:7a:51:60", "toby")
            back = [json.loads(line) for line in catalog.read_text().splitlines()]
            self.assertEqual(back[0]["name"], "toby-cam-0")
            self.assertNotIn("role", back[0])

    def test_a_role_needs_a_cataloged_cam_and_a_known_role(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            catalog = Path(tmp) / "devices.jsonl"
            boards = Path(tmp) / "boards.tsv"
            catalog.write_text(
                json.dumps({"type": "esp32-mesh", "name": "node-0", "wifi_mac": "7c:9e:bd:ed:c3:8c"}) + "\n"
            )
            boards.write_text("")
            with self.assertRaises(ValueError):
                fleet_catalog.role_mac(catalog, boards, "7c:9e:bd:ed:c3:8c", "printer")
            with self.assertRaises(ValueError):
                fleet_catalog.role_mac(catalog, boards, "44:bd:8d:00:00:01", "printer")
            with self.assertRaises(ValueError):
                fleet_catalog.role_mac(catalog, boards, "not-a-mac", "printer")
            with self.assertRaises(ValueError):
                fleet_catalog.role_mac(catalog, boards, "7c:9e:bd:ed:c3:8c", "garage")

    def test_learn_still_names_a_new_s3_as_a_cam(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            catalog = Path(tmp) / "devices.jsonl"
            boards = Path(tmp) / "boards.tsv"
            catalog.write_text("")
            boards.write_text("# name\twifi_mac\tchip\tusb_path\tnotes\n")
            fleet_catalog.learn(
                catalog,
                boards,
                "5",
                "44:bd:8d:7a:50:cc",
                "esp32s3",
                "0x68",
                "USB_JTAG",
                "303a:1001",
            )
            saved = json.loads(catalog.read_text())
            self.assertEqual(saved["type"], "esp32s3-cam")
            self.assertIs(saved["flash_ok"], True)


if __name__ == "__main__":
    unittest.main()
