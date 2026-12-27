"""The fold export and the article show the same six reviewed comparisons."""
import csv
import io
import json
import unittest
from collections import Counter
from decimal import Decimal

from scripts import assets, blend_summary as study


class Blends(unittest.TestCase):
    def setUp(self):
        self.source = assets.DOCS / "data/results.json"
        self.records = json.loads(self.source.read_text(), parse_float=Decimal)

    def test_paired_export_matches_article_and_metric_direction(self):
        stream = io.StringIO()
        study.export(self.records, stream)
        rows = list(csv.DictReader(io.StringIO(stream.getvalue())))
        self.assertEqual(len(rows), 70)
        self.assertEqual(Counter(row["outcome"] for row in rows), {"win": 42, "loss": 27, "tie": 1})
        html = (assets.DOCS / "blends.html").read_text()
        inline = json.loads(html.split('id="paired" type="application/json">')[1].split("</script>")[0])
        self.assertEqual(tuple(item["id"] for item in inline), study.FOLDS)
        self.assertEqual(len({(r["competition"], r["fold"]) for r in rows}), 70)
        for item in inline:
            paired = [r for r in rows if r["competition"] == item["title"]]
            self.assertEqual([r["fold"] for r in paired], ["Fold " + label for label in item["labels"]])
            for record, expected in zip(paired, item["deltas"]):
                sign = {"higher": 1, "lower": -1}[record["direction"]]
                value = sign * (Decimal(record["blend"]) - Decimal(record["scikit_learn_rust"]))
                self.assertEqual(Decimal(record["gain_over_scikit_learn_rust"]), value)
                self.assertAlmostEqual(float(value), expected, places=12)
                self.assertTrue(record["lab_report"].endswith("#" + item["id"]))

    def test_omit_nonpublic_and_unpaired_data(self):
        source = self.records[0]
        for update in (
            {"publicScoresOnly": True}, {"foldLabels": ["one"]}, {"blends": []},
            {"title": "=unsafe()"},
        ):
            with self.assertRaises(ValueError):
                study.export([{**source, **update}] + self.records[1:], io.StringIO())
        with self.assertRaises(ValueError):
            study.replace(study.END + study.START, self.source)
