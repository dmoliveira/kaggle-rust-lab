import csv
import io
import json
import re
import unittest
from collections import Counter
from fractions import Fraction
from pathlib import Path

from scripts import precision


def table(f):
    output = io.StringIO()
    f(output)
    return list(csv.DictReader(io.StringIO(output.getvalue())))


class PrecisionTests(unittest.TestCase):
    def test_same_inputs(self):
        script = Path(__file__).resolve().parents[1] / "docs/assets/precision.js"
        text = script.read_text()
        entries = re.findall(r"^    ([NESW]): (\[.*\]),?$", text, re.M)
        self.assertEqual(len(entries), 4)
        self.assertEqual(
            {key: tuple(map(tuple, json.loads(rows))) for key, rows in entries},
            precision.STORES,
        )
        rows = table(precision.forecasts)
        self.assertEqual(len(rows), 12)
        self.assertEqual(sum(int(row["stockout"]) for row in rows), 3)

    def test_totals_and_ties(self):
        score = precision.precision
        rows = [r for store in precision.STORES.values() for r in store]
        for example in (rows, rows[::-1]):
            self.assertEqual(score(example, 1), Fraction(38, 105))
            self.assertEqual(score(example, 2), Fraction(29, 36))
        self.assertEqual(score(precision.STORES["E"], 2), Fraction(1, 2))
        self.assertIsNone(score(precision.STORES["W"], 2))
        self.assertEqual(score([(1, 30), (1, 30)], 1), 1)
        self.assertEqual(score([(1, 80), (0, 80), (1, 80)], 1), Fraction(2, 3))

    def test_draws(self):
        rows = table(precision.draws)
        self.assertEqual([int(r["draw"]) for r in rows], list(range(1, 257)))
        self.assertEqual(len({r["stores"] for r in rows}), 256)
        self.assertEqual(
            Counter(r["result_B"] for r in rows),
            {"win": 230, "tie": 6, "loss": 19, "unsupported": 1},
        )
        patterns = {}
        for row in rows:
            label = row["stores"]
            key = tuple(sorted(label))
            values = tuple(row[k] for k in ("AP_A", "AP_B", "B_minus_A", "result_B"))
            self.assertEqual(values, patterns.setdefault(key, values))
            self.assertEqual(int(row["stockouts"]), 4 - label.count("W"))
            if label == "WWWW":
                self.assertEqual(values, ("", "", "", "unsupported"))
            else:
                a, b, delta = map(float, values[:3])
                self.assertAlmostEqual(b - a, delta, places=10)
        self.assertEqual(len(patterns), 35)
