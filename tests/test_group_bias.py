"""Independent sanity checks for the grouped-bias reference and stream format."""

import itertools
import math
import runpy
import struct
import unittest
from fractions import Fraction as F
from pathlib import Path

STUDY = Path(__file__).resolve().parents[1] / "reproductions" / "tr-89"
CHECK = runpy.run_path(str(STUDY / "check.py"))
ROOT = CHECK["root"]
BIAS = CHECK["exact"]


class TestBiasReference(unittest.TestCase):
    def test_rational_squares(self):
        for x in (
            F(0),
            F(1, 3),
            F(2, 7),
            F(2**1023),
            F(2**1024 - 2**971),
            F(1, 2**1074),
            F(5, 2**1075),
        ):
            self.assertEqual(ROOT(x * x), float(x))
        self.assertEqual(ROOT(F(2)), math.sqrt(2))

    def test_rounded_only_once(self):
        # Two square-root factors rounded to subnormals before hypot lose a unit.
        u = math.ulp(0.0)
        self.assertEqual(BIAS([(0, u, 1.0), (1, u * 2, 1.0)]), u * 2)
        self.assertEqual(BIAS([(0, u, 1.0), (0, 0.0, 1.0)]), 0.0)
        self.assertEqual(BIAS([(0, u, math.nextafter(1.0, 2.0)), (0, 0.0, 1.0)]), u)

    def test_ties_and_neighbors(self):
        for value in [0.0, math.ulp(0.0), 2.0**-1022, 1.0, 2.0**500, 2.0**1023]:
            a = F(value)
            b = F(math.nextafter(value, math.inf))
            middle = ((a + b) / 2) ** 2
            epsilon = (b - a) ** 2 / F(64)
            self.assertEqual(ROOT(middle - epsilon), float(a))
            self.assertEqual(ROOT(middle + epsilon), float(b))
            self.assertEqual(ROOT(middle), float((a + b) / 2))

    def test_every_order(self):
        h = 2.0**60
        for values in itertools.permutations([h, 1.0, -h]):
            self.assertEqual(BIAS([(0, x, 1.0) for x in values]), 1 / 3)

    def test_group_mass(self):
        values = [(0, 0.0, 1.0), (0, 2.0, 3.0), (1, -2.0, 2.0), (2, 1e300, 0.0)]
        self.assertEqual(BIAS(values), ROOT(F(17, 6)))

    def test_encoding(self):
        points = [("a", [(1, 2.0, 3.0)]), ("b", [(3, -4.0, 5.0), (2, 0.0, 0.0)])]
        self.assertEqual(
            CHECK["encode"](points),
            struct.pack("<11d", 1, 1, 2, 3, 2, 3, -4, 5, 2, 0, 0),
        )
