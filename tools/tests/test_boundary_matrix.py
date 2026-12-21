"""Negative controls for the native event replay."""

import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from verify_boundary_matrix import bits, parse


class BoundaryChecks(unittest.TestCase):
    def test_signed_zero_and_next_float(self):
        self.assertNotEqual(bits([[0.0, 0.0, 0.0]]), bits([[-0.0, 0.0, 0.0]]))
        self.assertNotEqual(
            bits([[1.0, 1.0, 0.0]]), bits([[1.0, math.nextafter(1.0, 2.0), 0.0]])
        )

    def test_empty_singleton_and_error(self):
        for lines, expected in [
            (["BEGIN,7,0", "END,7"], []),
            (["BEGIN,7,1", "ROW,7,0,1,1,0", "END,7"], [[1.0, 1.0, 0.0]]),
            (["ERROR,7,SPICE(INVALIDOPTION)"], "SPICE(INVALIDOPTION)"),
        ]:
            self.assertEqual(parse("gf", "7,query", iter(lines)), expected)

    def test_malformed(self):
        for lines in [
            ["BEGIN,7,-1", "END,7"],
            ["BEGIN,7,1", "ROW,7,1,1,1,0", "END,7"],
            ["BEGIN,7,1", "ROW,7,0,1,1", "END,7"],
            ["BEGIN,7,0", "END,8"],
            ["ERROR,8,SPICE(INVALIDOPTION)"],
        ]:
            with self.assertRaises(ValueError):
                parse("gf", "7,query", iter(lines))
