import csv
import io
import unittest
from collections import Counter
from pathlib import Path

from scripts import balanced


def read_table(function):
    stream = io.StringIO()
    function(stream)
    return list(csv.DictReader(io.StringIO(stream.getvalue())))


class BalancedTables(unittest.TestCase):
    def test_checkpoints(self):
        rows = read_table(balanced.checkpoints)
        self.assertEqual(len(rows), 8)
        self.assertEqual(
            min(rows, key=lambda row: float(row["log_loss"]))["epoch"], "8"
        )
        self.assertEqual(
            max(rows, key=lambda row: float(row["balanced_accuracy"]))["epoch"], "1"
        )
        self.assertAlmostEqual(float(rows[0]["balanced_accuracy"]), 28 / 33, places=11)
        self.assertAlmostEqual(float(rows[-1]["balanced_accuracy"]), 2 / 3, places=11)
        self.assertAlmostEqual(float(rows[-1]["accuracy"]), 102 / 106, places=11)
        script = Path(__file__).resolve().parents[1] / "docs/assets/balanced.js"
        self.assertIn(",".join(r["log_loss"] for r in rows), script.read_text())

    def test_draws(self):
        rows = read_table(balanced.draws)
        keys = [f"group{i}" for i in range(1, 5)]
        self.assertEqual(len(set(tuple(r[key] for key in keys) for r in rows)), 256)
        self.assertEqual(
            Counter(r["balanced_outcome_B"] for r in rows),
            {"win": 194, "tie": 6, "loss": 38, "undefined": 18},
        )
        for row in rows:
            missing = any(row["n" + str(k)] == "0" for k in (4, 17, 91))
            self.assertEqual(row["balanced_B_minus_A"] == "", missing)
            self.assertEqual(row["balanced_outcome_B"] == "undefined", missing)
            self.assertTrue(row["accuracy_B_minus_A"])
        original = rows[27]
        self.assertEqual([original[key] for key in keys], ["7", "23", "91", "105"])
        self.assertAlmostEqual(
            float(original["accuracy_B_minus_A"]), -4 / 19, places=11
        )
        self.assertAlmostEqual(float(original["balanced_B_minus_A"]), 1 / 9, places=11)
