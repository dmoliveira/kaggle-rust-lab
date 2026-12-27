"""A rank belongs to the team's best public score. Unsubmitted models are absent."""
import csv
import io
import json
import unittest
from decimal import Decimal

from scripts import public_scores


class PublicExportTests(unittest.TestCase):
    def test_export(self):
        out = io.StringIO()
        public_scores.export(out)
        lines = list(csv.DictReader(io.StringIO(out.getvalue())))
        events = json.loads(public_scores.RESULTS.read_text(encoding="utf-8"))
        self.assertEqual(set(public_scores.REPORTS), {row["id"] for row in events})
        self.assertEqual(len(lines), 26 + sum(len(e.get("iterations", [])) for e in events))
        self.assertEqual(len({r["tabrivet_issue"] for r in lines}), len(events))
        self.assertEqual(len({r["scikit_learn_rust_issue"] for r in lines}), len(events))
        for event in events:
            rows = [r for r in lines if r["competition"] == event["title"]]
            scored = [r for r in rows if r["team_rank"]]
            self.assertTrue(scored)
            for row in rows:
                self.assertEqual(row["board_utc"], event["boardAt"])
                self.assertEqual(row["team_rank"] != "", row["team_best"] == "yes")
                gap = Decimal(row["gap_to_leader"])
                self.assertEqual(gap, abs(Decimal(row["public_leader"]) - Decimal(row["public_score"])))
                self.assertTrue(row["lab_report"].endswith("#" + event["id"]))
            for row in scored:
                self.assertEqual(int(row["team_rank"]), event["place"])
                self.assertEqual(Decimal(row["gap_to_leader"]), min(Decimal(r["gap_to_leader"]) for r in rows))
        gpu = [r for r in lines if r["competition"] == "GPU Hotspot"]
        self.assertTrue({"0.81693", "5.05112", "5.01451"} <= {r["public_score"] for r in gpu})
        self.assertEqual({Decimal(r["public_score"]) for r in gpu if r["team_rank"]},
                         {min(Decimal(r["public_score"]) for r in gpu)})
        for row in lines:
            if row["team_rank"] == "1":
                self.assertEqual(Decimal(row["gap_to_leader"]), 0)

    def test_reject_unsafe_or_contradictory_records(self):
        row = json.loads(public_scores.RESULTS.read_text(encoding="utf-8"))[0]
        for update in [{"publicLeader": 0}, {"title": " =A1"}, {"competition": "../"}]:
            with self.assertRaises(ValueError):
                list(public_scores.rows([{**row, **update}]))
