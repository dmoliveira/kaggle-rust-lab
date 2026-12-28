import csv
import io
import json
import unittest
from copy import deepcopy
from decimal import Decimal

from scripts import paired


class PairedTests(unittest.TestCase):
    def setUp(self):
        self.cases = json.loads((paired.DATA / "checks.json").read_text())
        self.events = json.loads((paired.DATA / "results.json").read_text())

    def test_export_and_first_entry(self):
        first = next(paired.read())
        self.assertEqual(first["wins"], 11)
        self.assertEqual(first["change"], Decimal("0.00003"))
        self.assertEqual(round(first["mean"], 7), Decimal("0.0001587"))
        self.assertLess(first["low"], 0)
        self.assertGreater(first["high"], 0)
        original = json.loads((paired.DATA / "bank.json").read_text())
        self.assertEqual(self.cases[0]["pairs"], original["pairs"])
        self.assertEqual(self.cases[0]["splits"], original["labels"])
        output = io.StringIO()
        paired.export(output)
        rows = list(csv.DictReader(io.StringIO(output.getvalue())))
        self.assertEqual(len(rows), sum(len(case["pairs"]) for case in self.cases))
        for row in rows:
            self.assertEqual(Decimal(row["candidate_auc"]) - Decimal(row["reference_auc"]),
                             Decimal(row["change"]))
            if row["public_candidate"]:
                self.assertEqual(Decimal(row["public_candidate"]) - Decimal(row["public_reference"]),
                                 Decimal(row["public_change"]))
            else:
                self.assertEqual(row["public_change"], "")

    def test_held_back_is_distinct_from_a_tie(self):
        case = dict(self.cases[0], entry=None)
        trial = next(paired.trials(self.events, [case]))
        self.assertIsNone(trial["score"])
        self.assertIsNone(trial["change"])
        self.assertIn("Held back", paired.render([trial]))

    def test_reject_mismatched_pairs_and_unreviewed_material(self):
        first = self.cases[0]
        for patch in ({"baseline": 0.1}, {"entry": "missing"}, {"pairs": first["pairs"][1:]},
                      {"splits": ["1/1"] * 15}, {"interval": [0.2, -0.1]}, {"draws": 0},
                      {"label": "=FORMULA"}, {"file": "private"}, {"unit": "<script>"},
                      {"pooled": float("nan")}, {"event": "strela-03"}):
            with self.subTest(patch=patch), self.assertRaises(ValueError):
                list(paired.trials(self.events, [dict(deepcopy(first), **patch)]))
        with self.assertRaises(ValueError):
            list(paired.trials(self.events, [first, first]))
        with self.assertRaises(ValueError):
            paired.replace(paired.START, paired.DATA)
