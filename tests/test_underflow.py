"""Validate the synthetic comparison records without fetching a Rust project."""

import json
import math
import unittest

from scripts import check_underflow as check
from scripts import reproduce


class UnderflowChecks(unittest.TestCase):
    def test_patch_scope_and_receipts(self):
        root = check.EXPERIMENT
        report = json.loads((root / "measurements.json").read_text())
        project = reproduce.manifest()[0]["SK"]
        self.assertEqual(report["revision"], project["revision"])
        patch = root / "underflow.patch"
        self.assertEqual(report["patchSha256"], check.digest(patch))
        self.assertEqual(report["testSha256"], check.digest(check.FIXTURE))
        self.assertEqual(report["probeSha256"], check.digest(root / "probe.rs"))
        changes = [
            line
            for line in patch.read_text().splitlines()
            if line.startswith("diff --git ")
        ]
        self.assertEqual(changes, [f"diff --git a/{check.TARGET} b/{check.TARGET}"])
        self.assertEqual(report["original"]["source"], check.ORIGINAL)
        self.assertEqual(report["candidate"]["source"], check.CANDIDATE)
        original = report["original"]["checks"]
        candidate = report["candidate"]["checks"]
        self.assertEqual(len(original), 11)
        self.assertEqual(set(original), set(candidate))
        self.assertEqual(sum(v == "ok" for v in original.values()), 2)
        for test, status in original.items():
            self.assertEqual(status, "ok" if test.startswith("control_") else "FAILED")
        self.assertEqual(set(candidate.values()), {"ok"})
        for key in ["upstreamPassed", "upstreamIgnored"]:
            self.assertEqual(report["original"][key], report["candidate"][key])

    def test_matched_batches_and_reported_statistics(self):
        report = json.loads((check.EXPERIMENT / "measurements.json").read_text())
        rows = report["measurements"]
        self.assertEqual(report["summary"], check.summarize(rows))
        self.assertEqual(len(rows), 2 * len(check.CASES) * 20 * check.ROUNDS)
        self.assertTrue(
            all(math.isfinite(r["nsPerRow"]) and r["nsPerRow"] > 0 for r in rows)
        )
        for i in range(1, check.ROUNDS + 1):
            order = ["original", "candidate"] if i % 2 else ["candidate", "original"]
            both = [x for x in rows if x["round"] == i]
            self.assertEqual(list(dict.fromkeys(r["variant"] for r in both)), order)
            for variant in order:
                src = [r for r in both if r["variant"] == variant]
                text = "\n".join(
                    ",".join(
                        map(
                            str,
                            [
                                r["case"],
                                r["block"] + 1,
                                r["nsPerRow"],
                                r["normalizedRmse"],
                            ],
                        )
                    )
                    for r in src
                )
                self.assertEqual(src, check.read_probe(text, variant, i))
                with self.assertRaises(ValueError):
                    check.read_probe(text.split("\n", 1)[1], variant, i)
                with self.assertRaises(ValueError):
                    check.read_probe(text.replace("1.5715892074", "0", 1), variant, i)
                with self.assertRaises(ValueError):
                    check.read_probe(text + "\n" + text, variant, i)

    def test_field_note_matches_median_costs(self):
        report = json.loads((check.EXPERIMENT / "measurements.json").read_text())
        article = (check.EXPERIMENT.parents[1] / "docs" / "scale.html").read_text()
        rows = [line for line in article.splitlines() if '<tr data-case="' in line]
        self.assertEqual(len(rows), len(check.CASES))
        for case, row in zip(check.CASES, rows):
            measured = {
                item["variant"]: item["medianNs"]
                for item in report["summary"]
                if item["case"] == case
            }
            base = measured["original"]
            updated = measured["candidate"]
            self.assertIn(f'data-case="{case}"', row)
            self.assertIn(
                f"<td>{base:.2f}</td><td>{updated:.2f}</td><td>{updated/base:.2f}×</td>",
                row,
            )
