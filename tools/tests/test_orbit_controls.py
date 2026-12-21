"""Regenerate independent orbit controls without updating the fixtures."""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import capture_half_chords
import capture_orbit_edges
import capture_orbit_math


class OrbitControls(unittest.TestCase):
    def test_scalar_controls(self):
        self.assertEqual(
            (ROOT / "tests/golden/orbit_math.txt").read_text(),
            capture_orbit_math.capture(),
        )

    def test_midpoints(self):
        self.assertEqual(
            (ROOT / "tests/golden/orbit_half_chords.txt").read_text().splitlines(),
            list(capture_half_chords.rows()),
        )

    def test_oscltx(self):
        self.assertEqual(
            (ROOT / "tests/golden/orbit_edges.csv").read_text().splitlines(),
            list(capture_orbit_edges.rows()),
        )
