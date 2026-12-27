import csv
import io
import json
import unittest
from copy import deepcopy
from decimal import Decimal

from scripts import iteration_summary, iterations


class ProgressTests(unittest.TestCase):
    def setUp(self):
        self.events = json.loads(iterations.DATA.read_text())
        self.bank = next(e for e in self.events if e["id"] == "bank-08")

    def test_gain_direction_and_two_losses(self):
        # A lower error wins. Neither a worse candidate nor a tie resets the running best.
        event = {
            "id": "demo", "direction": "lower", "competition": "example", "title": "Example",
            "metric": "RMSE", "precision": 2, "boardAt": "2026-12-27T09:05:00Z",
            "models": [{"name": "TabRivet", "publicScore": 1.3},
                       {"name": "Scikit-learn in Rust", "publicScore": 1.4}],
            "otherEntries": [], "iterations": [],
        }
        for j, score in enumerate((1.25, 1.27, 1.25, 1.24)):
            name = f"Test {j}"
            event["otherEntries"].append(dict(name=name, publicScore=score))
            event["iterations"].append(dict(name=name, library="Combined", rank=3, teams=8,
                                             leader=1.2, at=f"2026-12-27T09:0{j}:00Z"))
        rows = list(iterations.history(event))
        self.assertEqual([str(r["change"]) for r in rows], ["0.05", "-0.02", "0.00", "0.01"])
        self.assertEqual([str(r["remaining_gap"]) for r in rows], ["0.05", "0.05", "0.05", "0.04"])
        self.assertEqual(iterations.best_by_column(event), [1.3, 1.4, 1.24])
        self.assertIn("step loss", iteration_summary.render([event]))
        self.assertIn("step tie", iteration_summary.render([event]))

    def test_public_records(self):
        rows = list(iterations.history(self.bank))
        self.assertEqual(rows[0]["change"], Decimal("0.00003"))
        self.assertEqual(rows[0]["remaining_gap"], Decimal("0.00270"))
        self.assertEqual(rows[0]["team_rank"], 6)
        data = json.loads((iterations.DATA.parent / "bank.json").read_text())
        self.assertEqual(data["labels"], self.bank["foldLabels"])
        self.assertEqual([p[0] for p in data["pairs"]], self.bank["models"][1]["scores"])
        out = io.StringIO()
        iterations.export(out)
        records = list(csv.DictReader(io.StringIO(out.getvalue())))
        self.assertEqual(len(records), sum(len(e.get("iterations", [])) for e in self.events))
        dates = [r["board_utc"] for r in records]
        self.assertEqual(dates, sorted(dates))

    def test_contradictory_board_and_unreviewed_fields(self):
        for patch in [{"leader": 0.9}, {"rank": 1}, {"name": "missing"}, {"teams": 0},
                      {"library": "other"}, {"at": "2030-01-01T12:00:00Z"}, {"file": "unapproved"}]:
            event = deepcopy(self.bank)
            event["iterations"][0].update(patch)
            with self.subTest(patch=patch), self.assertRaises(ValueError):
                list(iterations.history(event))
        with self.assertRaises(ValueError):
            iteration_summary.replace(iteration_summary.START, iterations.DATA)
