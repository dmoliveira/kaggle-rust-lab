"""Check integer accounting, paired support and data shared with the article."""
import csv
import io
import itertools
import re
import unittest
from collections import Counter
from fractions import Fraction as F
from pathlib import Path

from scripts import follow_up as lab


class FollowUpTest(unittest.TestCase):
    def test_order_and_tie_policy(self):
        a, b, c, d, e = lab.NORTH
        for x, y in ((a, c), (b, d), (b, e), lab.SOUTH[1:]):
            self.assertIsNone(lab.earlier(x, y))
            self.assertIsNone(lab.earlier(y, x))
        for row in lab.NORTH + lab.SOUTH:
            self.assertIsNone(lab.earlier(row, row))
        self.assertEqual(lab.earlier(a, b), (a, b))
        self.assertEqual(lab.earlier(b, a), (a, b))
        self.assertEqual(lab.earlier(b, c), (c, b))
        self.assertEqual(lab.compare([b, a]), (1, 1, 2))
        self.assertEqual(lab.compare([b, a, a]), (2, 2, 4))

    def test_weighting_and_support(self):
        n, s = lab.compare(lab.NORTH), lab.compare(lab.SOUTH)
        self.assertEqual((n, s), ((7, 11, 6), (2, 0, 4)))
        self.assertEqual(lab.combine(n, s, equal_sites=False), (F(11, 18), F(5, 9)))
        self.assertEqual(lab.combine(n, s, equal_sites=True), (F(11, 28), F(5, 7)))
        z = lab.compare([lab.NORTH[1]] * 5)
        self.assertIsNone(lab.combine(z, s, equal_sites=True))
        self.assertIsNone(lab.combine(z, z, equal_sites=False))
        self.assertEqual(lab.combine(z, s, equal_sites=False), (0, 1))
        for site in (lab.NORTH, lab.SOUTH):
            for reordered in itertools.permutations(site):
                self.assertEqual(lab.compare(site), lab.compare(reordered))

    def test_records_and_comparisons(self):
        buf = io.StringIO()
        lab.records(csv.writer(buf))
        rows = list(csv.DictReader(io.StringIO(buf.getvalue())))
        self.assertEqual(len(rows), 8)
        page = (Path(__file__).resolve().parents[1] / "docs/followup.html").read_text()
        self.assertEqual(
            re.findall(r'data-pump="([^"]+)"', page),
            [" ".join(row.values()) for row in rows],
        )
        buf = io.StringIO()
        lab.comparisons(csv.writer(buf))
        rows = list(csv.DictReader(io.StringIO(buf.getvalue())))
        self.assertEqual(len(rows), 13)
        self.assertEqual(sum(bool(r["earlier_failure"]) for r in rows), 9)
        for row in rows:
            self.assertEqual(row["first"][0], row["second"][0])
            self.assertEqual(bool(row["credit_A"]), bool(row["earlier_failure"]))
            self.assertEqual(bool(row["credit_B"]), bool(row["earlier_failure"]))

    def test_every_ordered_draw(self):
        sites, pairs = Counter(), Counter()

        class Check:
            def writerow(inner, record):
                num, north, south, *counts, site, pair = record
                if num == "draw":
                    return
                self.assertEqual(num, 1 + sum(sites.values()))
                for equal, expected, tally in ((True, site, sites), (False, pair, pairs)):
                    result = lab.combine(counts[:3], counts[3:], equal_sites=equal)
                    if result is None:
                        outcome = "undefined"
                    else:
                        a, b = result
                        outcome = "tie" if a == b else ("A" if a > b else "B")
                    self.assertEqual(outcome, expected)
                    tally[expected] += 1

        lab.draws(Check())
        self.assertEqual(sum(pairs.values()), 5**5 * 3**3)
        self.assertEqual(sites, {"B": 46980, "tie": 7560, "undefined": 29835})
        self.assertEqual(pairs, {"B": 28800, "tie": 8640, "A": 46080, "undefined": 855})
