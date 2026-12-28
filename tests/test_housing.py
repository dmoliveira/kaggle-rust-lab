import csv
import io
import unittest
from copy import deepcopy

from scripts import housing


class HousingTests(unittest.TestCase):
    def setUp(self):
        self.data = housing.read()

    def test_compare_disjoint_forecasts(self):
        folds = self.data["folds"]
        self.assertEqual(sum(a["prior"] > a["combined"] for a in folds), 14)
        for seed in (42, 73, 101):
            row = housing.pooled([r for r in folds if r["seed"] == seed])
            self.assertGreater(row["prior"], row["combined"])
        annual = self.data["years"]
        self.assertEqual([r["year"] for r in annual if r["prior"] < r["combined"]], [2010])
        pooled = housing.pooled(annual)
        self.assertAlmostEqual(pooled["prior"] - pooled["combined"], 0.00167439, places=7)
        self.assertGreater(housing.pooled(annual[:-1])["prior"], pooled["prior"])

    def test_reject_misaligned_or_nonfinite_summaries(self):
        for name, key, value in [
            ("folds", "seed", 73), ("folds", "homes", 1), ("years", "prior", .2),
            ("years", "combined", float("nan")), ("years", "year", 2011),
            ("years", "homes", 0), ("years", "homes", True),
        ]:
            broken = deepcopy(self.data)
            broken[name][0][key] = value
            with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                housing.check(broken)
        with self.assertRaises(ValueError):
            housing.pooled([])

    def test_display_and_csv_use_identical_inputs(self):
        f = io.StringIO()
        housing.export(f)
        rows = list(csv.DictReader(io.StringIO(f.getvalue())))
        self.assertEqual(len(rows), 18)
        html = housing.render(self.data)
        self.assertEqual(housing.replace(html), html)
        for row in rows[-3:]:
            self.assertIn('value="' + row["year"] + '"', html)
            self.assertIn('data-before="' + str(float(row["earlier_rmsle"])) + '"', html)
            self.assertIn('data-after="' + str(float(row["combined_rmsle"])) + '"', html)
        with self.assertRaises(ValueError):
            housing.replace(html + html)
