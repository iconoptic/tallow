"""The Flexus command planner. No radio: the bytes are what the 2026-11-30 listen showed."""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import klipsch_ble  # noqa: E402


class Plan(unittest.TestCase):
    def test_status_and_blank_write_nothing(self):
        self.assertIsNone(klipsch_ble.plan("status", 20))
        self.assertIsNone(klipsch_ble.plan("", 20))

    def test_volume_steps_and_clamps(self):
        self.assertEqual(klipsch_ble.plan("volume up", 20), (klipsch_ble.BAR_VOLUME, bytes([21])))
        self.assertEqual(klipsch_ble.plan("volume down", 20), (klipsch_ble.BAR_VOLUME, bytes([19])))
        self.assertEqual(klipsch_ble.plan("volume up", 255), (klipsch_ble.BAR_VOLUME, bytes([255])))
        self.assertEqual(klipsch_ble.plan("volume down", 0), (klipsch_ble.BAR_VOLUME, bytes([0])))
        self.assertEqual(klipsch_ble.plan("volume 14", 20), (klipsch_ble.BAR_VOLUME, bytes([14])))

    def test_volume_rejects_a_byte_it_cannot_write(self):
        with self.assertRaises(ValueError):
            klipsch_ble.plan("volume 256", 20)

    def test_input_is_the_id_and_a_zero_byte(self):
        self.assertEqual(klipsch_ble.plan("input 1", 20), (klipsch_ble.BAR_INPUT, bytes([1, 0])))
        self.assertEqual(klipsch_ble.plan("input 5", 20), (klipsch_ble.BAR_INPUT, bytes([5, 0])))
        with self.assertRaises(ValueError):
            klipsch_ble.plan("input 4", 20)

    def test_dialog_mute_and_transport(self):
        self.assertEqual(klipsch_ble.plan("dialog 3", 20), (klipsch_ble.BAR_DIALOG, bytes([3])))
        self.assertEqual(klipsch_ble.plan("mute 1", 20), (klipsch_ble.BAR_MUTE, b"\x01"))
        self.assertEqual(klipsch_ble.plan("mute 0", 20), (klipsch_ble.BAR_MUTE, b"\x00"))
        self.assertEqual(klipsch_ble.plan("play", 20), (klipsch_ble.BAR_PLAY, b"\x01"))
        self.assertEqual(klipsch_ble.plan("next", 20), (klipsch_ble.BAR_NEXT, b"\x00"))
        self.assertEqual(klipsch_ble.plan("prev", 20), (klipsch_ble.BAR_PREV, b"\x00"))
        with self.assertRaises(ValueError):
            klipsch_ble.plan("dialog 4", 20)

    def test_factory_reset_is_not_a_command(self):
        with self.assertRaises(ValueError):
            klipsch_ble.plan("write da6d0fe8 00", 20)
        for words in ("status", "volume up", "input 2", "dialog 0", "play", "next", "prev"):
            action = klipsch_ble.plan(words, 20)
            if action is not None:
                self.assertNotIn("fe8", action[0])

    def test_decode_matches_the_listen(self):
        self.assertEqual(klipsch_ble.decode_bar(klipsch_ble.BAR_VOLUME, bytes([0x14])), 20)
        self.assertEqual(klipsch_ble.decode_bar(klipsch_ble.BAR_MUTE, b"\x01"), True)
        self.assertEqual(klipsch_ble.decode_bar(klipsch_ble.BAR_MUTE, b"\x00"), False)
        self.assertEqual(klipsch_ble.decode_bar(klipsch_ble.BAR_INPUT, bytes([2, 0])), 2)
        self.assertIsNone(klipsch_ble.decode_bar(klipsch_ble.BAR_VOLUME, b""))


if __name__ == "__main__":
    unittest.main()
