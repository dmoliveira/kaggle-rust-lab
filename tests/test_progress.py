"""Test a closed leaderboard with more precision than the original public display."""

import csv
import io
import unittest
from copy import deepcopy
from decimal import Decimal

from scripts import iterations, progress


class RoundTests(unittest.TestCase):
    def setUp(self):
        self.events, self.snap = progress.read()
        (self.dal,) = [r for r in self.events if r["id"] == "dal-06"]

    def test_opening_and_checkpoint_are_distinct(self):
        rows = list(progress.progress(self.events, self.snap))
        self.assertEqual(len(rows), 10)
        self.assertEqual(sum(r["opening"] != r["current"] for r in rows), 10)
        self.assertEqual(sum(r["gain"] > 0 for r in rows), 5)
        self.assertEqual(sum(r["gain"] > 0 and r["places_gained"] > 0 for r in rows), 4)
        by = {r["id"]: r for r in rows}
        self.assertEqual(by["thermal-10"]["opening"], "5.05112")
        self.assertEqual(by["thermal-10"]["first_best"], "0.81693")
        self.assertEqual(by["house-04"]["gain"], Decimal("0.00103"))
        self.assertEqual(by["house-04"]["places_gained"], 133)
        self.assertEqual(by["space-05"]["gain"], 0)
        self.assertEqual(by["space-05"]["places_gained"], 1)
        self.assertEqual(by["dal-06"]["places_gained"], -6)
        self.assertEqual(by["dal-06"]["gain"], Decimal("0.00095"))

    def test_precision_after_close_does_not_change_history(self):
        history = list(iterations.history(self.dal))
        self.assertEqual([str(r["change"]) for r in history], ["0.001", "-0.013"])
        self.assertEqual([str(r["public_first"]) for r in history], ["0.991", "0.991"])
        self.assertEqual(history[0]["team_rank"], 131)
        self.assertEqual(self.dal["place"], 140)
        for kind in ("missing", "wrong", "impossible"):
            event = deepcopy(self.dal)
            old = event["iterationSnapshot"]
            key = event["privateEntry"]
            if kind == "missing":
                del old["scores"][key]
            if kind == "wrong":
                old["scores"][key] = Decimal("0.886")
            if kind == "impossible":
                old["precision"] = 6
            with self.subTest(kind=kind), self.assertRaises(ValueError):
                list(iterations.history(event))

    def test_final_pairing(self):
        rows = {r["entry"]: r for r in progress.closing(self.events)}
        self.assertEqual([k for k, r in rows.items() if r["final_rank"]], ["D"])
        self.assertEqual(rows["D"]["final_rank"], 146)
        self.assertEqual(rows["D"]["teams"], 294)
        self.assertEqual(rows["D"]["private_gap"], Decimal("0.11129"))
        self.assertEqual(rows["D"]["private"] - rows["A"]["private"], Decimal("0.01082"))
        self.assertEqual(rows["D"]["private"] - rows["F"]["private"], Decimal("0.01180"))
        for side in ("private", "public"):
            self.assertEqual("".join(sorted(rows, key=lambda k: rows[k][side])), "FABCD")
        # The verified match supplies the rank. No inference from a maximum.
        self.dal["privateEntry"] = rows["A"]["name"]
        (placed,) = [r for r in progress.closing(self.events) if r["final_rank"]]
        self.assertEqual(placed["entry"], "A")
        self.dal["privateEntry"] = "TabRivet"
        with self.assertRaises(ValueError):
            list(progress.closing(self.events))

    def test_bad_snapshot_and_stale_timestamps(self):
        for field, value in (
            ("rank", 0),
            ("teams", 139),
            ("best", "0.88600"),
            ("at", "2026-12-27T02:00Z"),
            ("at", "2027-01-01T12:00Z"),
            ("account", "do not publish"),
        ):
            test = deepcopy(self.snap)
            test["dal-06"]["current"][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                list(progress.progress(self.events, test))
        with self.assertRaises(ValueError):
            progress.replace(progress.START + progress.END)

    def test_export_boundaries(self):
        for mode, count in (("progress", 10), ("dal", 5)):
            out = io.StringIO()
            progress.export(out, mode)
            rows = list(csv.DictReader(io.StringIO(out.getvalue())))
            self.assertEqual(len(rows), count)
            self.assertFalse(any(key in rows[0] for key in ("email", "path", "filename", "team_id")))
        with self.assertRaises(ValueError):
            progress.export(io.StringIO(), "other")
