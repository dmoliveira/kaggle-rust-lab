"""Data and rendering tests for the consolidated competition page."""

import csv
import json
import unittest
from pathlib import Path

from scripts import standings
from scripts.iterations import best_by_column


DOCS = Path(__file__).resolve().parents[1] / "docs"


class PublicStandings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with (DOCS / "data/standings.csv").open(encoding="utf-8", newline="") as stream:
            cls.rows = list(csv.DictReader(stream))
        cls.html = (DOCS / "standings.html").read_text()

    def test_static_table(self):
        standings.validate(self.rows)
        self.assertIn(standings.content(self.rows), self.html)
        n_live = sum(not row["final_score"] for row in self.rows)
        self.assertEqual(self.html.count('class="board-row'), n_live)
        self.assertEqual(self.html.count('class="closed"'), len(self.rows) - n_live)
        for row in self.rows:
            self.assertIn(standings.link(row), self.html)

    def test_match_to_detailed_results(self):
        indexed = {r["competition"]: r for r in self.rows}
        for record in json.loads((DOCS / "data/results.json").read_bytes()):
            row = indexed[record["competition"]]
            better = max if record["direction"] == "higher" else min
            score = better(x for x in best_by_column(record) if x is not None)
            self.assertEqual(float(row["best"]), score)
            self.assertEqual(row["direction"], record["direction"])
            self.assertEqual(float(row["leader"]), record["publicLeader"])
            self.assertEqual(int(row["rank"]), record["place"])
            self.assertEqual(int(row["teams"]), record["teams"])
            self.assertEqual(row["score_utc"], record["boardAt"])
            self.assertEqual(row["rank_utc"], record["teamsAt"])
            if record.get("privatePlace"):
                self.assertEqual(int(row["final_rank"]), record["privatePlace"])
                self.assertEqual(float(row["final_leader"]), record["privateWinner"])
                entry, = [
                    e for e in record["models"] + record.get("blends", []) + record.get("otherEntries", [])
                    if e["name"] == record["privateEntry"]
                ]
                self.assertEqual(float(row["final_score"]), entry["privateScore"])
            else:
                self.assertFalse(row["final_score"])

    def test_fails_closed_on_ambiguous_inputs(self):
        live = next(r for r in self.rows if not r["final_score"])
        final = next(r for r in self.rows if r["final_score"])
        wrong = "0" if live["direction"] == "higher" else "999.0"
        for invalid in (
            [live, live],
            [dict(live, competition="x/../../bad")],
            [dict(live, rank="0")],
            [dict(live, rank=str(1 + int(live["teams"])))],
            [dict(live, best="NaN")],
            [dict(live, leader=wrong)],
            [dict(live, deadline_utc="2000-01-01T00:00:00Z")],
            [dict(final, final_rank="")],
            [dict(final, final_rank="0")],
            [dict(final, final_leader="0")],
        ):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                standings.validate(invalid)
        with self.assertRaises(ValueError):
            standings.content([dict(live, score_utc="2001-01-01T00:00:00Z")])
        with self.assertRaises(ValueError):
            standings.replace(standings.END + standings.START)

    def test_exact_displayed_gap_and_field_endpoints(self):
        self.assertEqual(standings.gap({"best": "0.81118", "leader": "0.80748"}), "0.00370")
        self.assertEqual(standings.gap({"best": "0.05110", "leader": "0.05111"}), "0.00001")
        r = dict(self.rows[0], first_rank="1", first_teams="50", rank="10", teams="10",
                 title="<img>", metric="A & B")
        html = standings.one_row(r, standings.parse_time(r["score_utc"]))
        self.assertIn("--start:0.000%;--now:100.000%", html)
        self.assertIn("&lt;img&gt;", html)
        self.assertIn("A &amp; B", html)
        self.assertNotIn("<img>", html)

    def test_seventy_two_hours_is_half_open(self):
        now = standings.parse_time("2026-12-01T00:00:00Z")
        for value, expected in (
            ("2026-12-01T00:00:00Z", 1), ("2026-12-03T23:59:59Z", 1),
            ("2026-12-04T00:00:00Z", 0), ("", 0),
        ):
            row = dict(self.rows[0], deadline_utc=value)
            self.assertIn(f'data-soon="{expected}"', standings.one_row(row, now))
