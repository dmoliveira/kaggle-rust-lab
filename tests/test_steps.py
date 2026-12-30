"""The public measurements, page and runnable example must agree."""
import ast
import base64
import csv
import json
import struct
from pathlib import Path
import unittest
from unittest.mock import patch

from scripts import verify_paired

REPO = Path(__file__).resolve().parents[1]
DOCS = REPO / "docs"


class SolverCheck(unittest.TestCase):
    def test_four_cold_fits(self):
        html = (DOCS / "steps.html").read_text()
        with (DOCS / "data/solver.csv").open(newline="") as source:
            rows = list(csv.DictReader(source))
        self.assertEqual([(r["sample"], r["order"], r["method"]) for r in rows], [
            ("A", "1", "identity"), ("A", "2", "centered"),
            ("B", "1", "centered"), ("B", "2", "identity"),
        ])
        self.assertIn(verify_paired.REVISION, html)
        differences = []
        for sample in ("A", "B"):
            a, b = [r for r in rows if r["sample"] == sample]
            for col in ("rows", "inputs", "encoded_columns"):
                self.assertEqual(a[col], b[col])
            differences.append(abs(float(a["objective"]) - float(b["objective"])))
        self.assertEqual(f"{max(differences) * 1e9:.2f}", "7.28")
        self.assertIn("7.28 × 10<sup>−9", html)
        for r in rows:
            self.assertEqual(int(r["inputs"]), 52)
            self.assertEqual(int(r["checked_probabilities"]), 64)
            self.assertLessEqual(float(r["max_replay_error"]), 1.12e-16)
            self.assertLessEqual(float(r["gradient_max"]), 1e-6)
            self.assertLess(int(r["iterations"]), 500)
            self.assertIn(f'<td>{float(r["objective"]):.9f}</td>', html)
            self.assertIn(f'<td>{int(r["rows"]):,}</td>', html)
            self.assertIn(f'<strong>{r["evaluations"]}</strong>', html)
            self.assertIn(f'width:{int(r["evaluations"])/4:g}%', html)
        totals = []
        for mode in ("identity", "centered"):
            group = [r for r in rows if r["method"] == mode]
            totals.append(sum(int(r["evaluations"]) for r in group))
            for field, unit, digits in (("iterations", "", 0), ("evaluations", "", 0),
                                         ("fit_seconds", " s", 3), ("cpu_seconds", " s", 2),
                                         ("peak_rss_mib", " MiB", 2)):
                combine = max if field == "peak_rss_mib" else sum
                value = combine(float(r[field]) for r in group)
                self.assertIn(f"<td>{value:.{digits}f}{unit}</td>", html)
        before, after = totals
        self.assertIn(f"<b>{before-after}</b> fewer", html)
        self.assertIn(f"−{(before-after)/before:.1%}", html)

    def test_attrition_comparison_keeps_the_original_blend(self):
        html = (DOCS / "steps.html").read_text()
        with (DOCS / "data/attrition-checks.csv").open(newline="") as source:
            rows = list(csv.DictReader(source))
        self.assertEqual([r["comparison"] for r in rows], [
            "development_original", "development_centered", "reserve",
            "fold_1", "fold_2", "fold_3", "fold_4", "fold_5", "pooled",
        ])
        data = json.loads((DOCS / "data/results.json").read_text())
        event, = (e for e in data if e["competition"] == "playground-series-s6e12")
        original = event["blends"][0]
        self.assertEqual(original["publicScore"], 0.83730)
        original_scores = original["scores"]
        self.assertEqual(len(original_scores), 5)
        self.assertEqual(rows[0]["earlier_auc"], rows[1]["earlier_auc"])
        self.assertEqual(rows[0]["held_rows"], rows[1]["held_rows"])
        self.assertEqual(int(rows[1]["held_rows"]) + int(rows[2]["held_rows"]), 699689)
        self.assertEqual(sum(int(r["held_rows"]) for r in rows[3:8]), 699689)
        self.assertEqual(int(rows[-1]["held_rows"]), 699689)
        for i, row in enumerate(rows):
            gain = float(row["later_auc"]) - float(row["earlier_auc"])
            self.assertGreater(gain, 0)
            if i < 2:
                self.assertEqual(f"{gain:.6f}", "0.000403")
            elif i < 8:
                self.assertIn(f"{gain:.6f}", html)
            if 3 <= i < 8:
                self.assertAlmostEqual(float(row["earlier_auc"]), original_scores[i - 3], places=9)
                self.assertIn(f'width:{gain * 200000:.2f}%', html)
            if i == 8:
                self.assertGreaterEqual(gain, 0.0002)
                for key in ("auc", "brier", "log_loss"):
                    left, right = (float(row[side + "_" + key]) for side in ("earlier", "later"))
                    if key != "auc":
                        self.assertLess(right, left)
                    self.assertIn(f"{left:.6f} to {right:.6f}", html)
        entry, = (r for r in event["otherEntries"] if r["name"] == "Combined · Joint V2")
        self.assertEqual(entry["publicScore"], 0.83781)
        observation, = (r for r in event["iterations"] if r["name"] == entry["name"])
        self.assertEqual((observation["rank"], observation["teams"]), (1707, 3299))
        self.assertIn("0.83730 to 0.83781", html)

    def test_only_the_example_is_staged(self):
        import tempfile

        with tempfile.TemporaryDirectory() as directory, patch.object(verify_paired, "prepare") as prepare:
            root = Path(directory)
            package = verify_paired.install(root, None)
            prepare.assert_called_once_with("SK", {"revision": verify_paired.REVISION}, root / "pinned/sk", None)
            self.assertEqual(
                set(verify_paired.FILES),
                {p.relative_to(package).as_posix() for p in package.rglob("*") if p.is_file()},
            )
            for name in verify_paired.FILES:
                self.assertEqual((package / name).read_bytes(), (REPO / "reproductions/paired" / name).read_bytes())

    def test_offline_requires_local_repository(self):
        with patch("sys.stderr"), patch.object(verify_paired, "install") as install:
            with self.assertRaises(SystemExit) as stopped:
                verify_paired.main(["--offline"])
            self.assertEqual(stopped.exception.code, 2)
            install.assert_not_called()

    def test_notebook_embeds_the_recorded_rows(self):
        book = json.loads((REPO / "reproductions/steps.ipynb").read_text())
        cells = book["cells"]
        self.assertEqual(len(cells), len({c["id"] for c in cells}))
        code = [c for c in cells if c["cell_type"] == "code"]
        self.assertEqual([c["execution_count"] for c in code], list(range(1, 8)))
        results = {}
        for cell in code:
            tree = ast.parse("".join(cell["source"]))
            if cell["id"] == "measurements":
                source = ast.literal_eval(tree.body[0].value)
                self.assertEqual(source + "\n", (DOCS / "data/solver.csv").read_text())
            for out in cell["outputs"]:
                self.assertIn(out["output_type"], ("stream", "display_data", "execute_result"))
                if out["output_type"] == "stream":
                    self.assertEqual(out["name"], "stdout")
                else:
                    results[cell["id"]] = out["data"]
        self.assertIn("measurements", results)
        for chart in ("work-chart", "oval-chart"):
            image = base64.b64decode("".join(results[chart]["image/png"]))
            self.assertEqual(image[:8], b"\x89PNG\r\n\x1a\n")
            width, height = struct.unpack(">II", image[16:24])
            self.assertGreaterEqual(width, 780)
            self.assertGreaterEqual(height, 330)
        for key in ("measurements", "totals", "curvature"):
            markup = "".join(results[key]["text/html"])
            self.assertIn("<table>", markup)
            self.assertNotIn("<script", markup)
        self.assertIn("steps.ipynb", (DOCS / "steps.html").read_text())
