"""The wiring diagram and the pin table in the device note must agree."""

from __future__ import annotations

import re
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NOTE = ROOT / "docs" / "devices" / "epaper-bt-node.md"
PLAN = ROOT / "docs" / "plans" / "2026-11-30-epaper-bt-node" / "a-hardware.md"
SVG = ROOT / "docs" / "devices" / "epaper-bt-node-wiring.svg"
DISPLAY_PINS = ("VCC", "GND", "DIN", "CLK", "CS", "DC", "RST", "BUSY")


def pin_rows(path: Path) -> dict[str, tuple[str, str]]:
    """Display pin -> (XIAO pin, GPIO), from the first wiring table in the file."""
    rows: dict[str, tuple[str, str]] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) >= 3 and cells[0] in DISPLAY_PINS and cells[0] not in rows:
            rows[cells[0]] = (cells[1], cells[2])
    return rows


def svg_texts() -> list[str]:
    root = ET.fromstring(SVG.read_text(encoding="utf-8"))
    return ["".join(node.itertext()).strip() for node in root.iter("{http://www.w3.org/2000/svg}text")]


class WiringDiagram(unittest.TestCase):
    def test_the_diagram_is_well_formed_and_has_a_title_and_description(self) -> None:
        root = ET.fromstring(SVG.read_text(encoding="utf-8"))
        tags = {child.tag.split("}")[1] for child in root}
        self.assertIn("title", tags)
        self.assertIn("desc", tags)

    def test_every_display_pin_in_the_note_is_drawn_with_the_same_xiao_pin_and_gpio(self) -> None:
        rows = pin_rows(NOTE)
        self.assertEqual(set(rows), set(DISPLAY_PINS))
        texts = svg_texts()
        for display, (xiao, gpio) in rows.items():
            self.assertIn(display, texts, display)
            self.assertIn(xiao, texts, f"{display}: {xiao}")
            if gpio:
                self.assertIn(gpio, texts, f"{display}: {gpio}")

    def test_the_plan_table_and_the_note_table_match(self) -> None:
        self.assertEqual(pin_rows(PLAN), pin_rows(NOTE))

    def test_the_diagram_draws_nothing_the_note_does_not_wire(self) -> None:
        wired = {xiao for xiao, _ in pin_rows(NOTE).values()}
        drawn = {t for t in svg_texts() if re.fullmatch(r"D\d+|3V3|GND", t)}
        self.assertEqual(drawn - {"GND"}, wired - {"GND"})


if __name__ == "__main__":
    unittest.main()
