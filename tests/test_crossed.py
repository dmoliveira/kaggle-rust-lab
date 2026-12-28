"""Independent checks on all sparse two-axis examples."""

import csv
import unittest
from collections import Counter
from io import StringIO
from itertools import product
from math import sqrt

from scripts import crossed


class TwoFactors(unittest.TestCase):
    def test_disjoint_splits(self):
        totals = Counter()
        for a, b in product("ABC", "XYZ"):
            parts = crossed.plan(a, b)
            self.assertEqual(tuple(parts), crossed.ROLES)
            ids = [k for group in parts.values() for k in group]
            self.assertEqual(sorted(ids), list(range(9)))
            for name, ids in parts.items():
                totals[name] += len(ids)
                for k in ids:
                    depot, family = crossed.ROWS[k][:2]
                    self.assertEqual(depot == a, name in ("new_depot", "both_new"))
                    self.assertEqual(family == b, name in ("new_family", "both_new"))
            self.assertEqual(bool(parts["both_new"]), a + b not in {"AZ", "CX"})
        self.assertEqual([totals[k] for k in crossed.ROLES], [36, 18, 18, 9])
        self.assertEqual(crossed.plan("B", "Y")["train"], (0, 1, 7, 8))
        self.assertEqual(crossed.plan("A", "X")["both_new"], (0, 1))

    def test_weighted_reference(self):
        rows = list(crossed.draws())
        self.assertEqual(len({(d["depots"], d["families"]) for d in rows}), 729)
        self.assertEqual(sum(d["readings"] for d in rows), 6561)
        self.assertEqual(sum(d["pair_copies"] == 7 for d in rows), 216)
        for d in rows:
            a, b = d["depots"], d["families"]
            weights = [a.count(i) * b.count(j) for i, j, *_ in crossed.ROWS]
            n = sum(weights)
            self.assertEqual(n, d["readings"])
            if not n:
                self.assertIn(a + b, {"AAAZZZ", "CCCXXX"})
                self.assertIsNone(d["mae_gain"])
                self.assertIsNone(d["rmse_gain"])
                continue
            errors = [5, 5, 4, 1, 1, 3, 1, 1, 1]
            total = sum(w * v for w, v in zip(weights, errors, strict=True))
            squares = sum(w * v * v for w, v in zip(weights, errors, strict=True))
            self.assertAlmostEqual(d["mae_gain"], total / n - 2)
            self.assertAlmostEqual(d["rmse_gain"], sqrt(squares / n) - 2)

    def test_csv_and_empty_draws(self):
        for key, size in (
            ("sessions", 9),
            ("splits", 9),
            ("summary", 6),
            ("draws", 729),
        ):
            stream = StringIO()
            crossed.export(stream, key)
            records = list(csv.DictReader(StringIO(stream.getvalue())))
            self.assertEqual(len(records), size)
            if key == "draws":
                empty = [d for d in records if d["mae"] == "empty"]
                self.assertEqual(len(empty), 2)
                for d in empty:
                    self.assertEqual(
                        (d["mae_gain"], d["rmse_gain"], d["rmse"]), ("", "", "empty")
                    )
            if key == "summary":
                self.assertEqual(
                    {(d["mae"], d["rmse"]): int(d["draws"]) for d in records},
                    {
                        ("better", "better"): 423,
                        ("worse", "worse"): 217,
                        ("tie", "better"): 15,
                        ("worse", "tie"): 9,
                        ("worse", "better"): 63,
                        ("empty", "empty"): 2,
                    },
                )

    def test_input_validation(self):
        for a, b in (("AB", "Z"), (None, "X"), (["A"], "Y"), ("A", ""), ("X", "B")):
            with self.assertRaises(ValueError):
                crossed.plan(a, b)
        for a, b in (
            ("AAA", "XY"),
            ("AAB", "XAB"),
            ("ABC", None),
            ("ABC", ["X", "Y", "Z"]),
        ):
            with self.assertRaises(ValueError):
                crossed.evaluate(a, b)
        with self.assertRaises(ValueError):
            crossed.export(StringIO(), "raw")
