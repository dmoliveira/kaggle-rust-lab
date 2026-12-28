import csv
from io import StringIO
from itertools import product
import unittest

from scripts.selection import counts, export


class SelectionTests(unittest.TestCase):
    def test_small_cases_by_enumeration(self):
        for n, m in [(1, 1), (2, 4), (4, 3), (3, 2), (7, 1)]:
            scores = [
                max(sum(row[i:i+n]) for i in range(0, n*m, n))
                for row in product([0, 1], repeat=n*m)
            ]
            self.assertEqual(counts(n, m), (len(scores), sum(scores), sum(10*k >= 7*n for k in scores)))

    def test_every_setting_and_the_article(self):
        output = StringIO()
        export(output)
        data = list(csv.DictReader(StringIO(output.getvalue())))
        self.assertEqual(len(data), 400)
        for i, record in enumerate(data):
            n, m = (20, 40, 100, 200)[i // 100], i % 100 + 1
            self.assertEqual((int(record["cases"]), int(record["attempts"])), (n, m))
            self.assertEqual(int(record["correct_for_70_percent"]), 7*n//10)
            self.assertEqual(record["expected_fresh_accuracy"], "0.5")
            selected = float(record["expected_selected_accuracy"])
            self.assertAlmostEqual(float(record["selection_gap"]), selected - 0.5)
            if m == 1:
                self.assertEqual(selected, 0.5)
            else:
                self.assertGreater(selected, float(data[i-1]["expected_selected_accuracy"]))
        self.assertEqual(f"{float(data[124]['expected_selected_accuracy']):.1%}", "65.4%")
        self.assertEqual(f"{float(data[124]['probability_at_least_70_percent']):.1%}", "18.8%")

    def test_invalid_counts(self):
        for args in [(0, 5), (201, 5), (50, 0), (1, 101), (3.0, 2), (2, True)]:
            with self.assertRaises(ValueError):
                counts(*args)
