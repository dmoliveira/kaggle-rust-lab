"""Check the portable notebook without installing a plotting runtime on CI."""

import ast
import base64
import json
import unittest
from pathlib import Path


class MeterNotebookTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        file = Path(__file__).resolve().parents[1] / "reproductions/meter.ipynb"
        cls.book = json.loads(file.read_text(encoding="utf-8"))
        cls.cells = cls.book["cells"]
        cls.code = [cell for cell in cls.cells if cell["cell_type"] == "code"]

    def test_readable_order_and_outputs(self):
        self.assertEqual(self.book["nbformat"], 4)
        self.assertEqual(self.book["metadata"]["kernelspec"]["name"], "python3")
        self.assertEqual(len(set(c["id"] for c in self.cells)), len(self.cells))
        self.assertTrue(self.cells[0]["source"][0].startswith("# When a better"))
        self.assertEqual(self.cells[-1]["id"], "conclusion")
        self.assertEqual([c["execution_count"] for c in self.code], list(range(1, 7)))
        self.assertIn("Passed all 101 settings", "".join(self.code[-1]["outputs"][-1]["text"]))
        imports = set()
        for cell in self.code:
            tree = ast.parse("".join(cell["source"]))
            for node in ast.walk(tree):
                if isinstance(node, ast.Import):
                    imports.update(part.name for part in node.names)
                if isinstance(node, ast.ImportFrom):
                    imports.add(node.module)
        self.assertEqual(imports, {"fractions", "typing", "matplotlib.pyplot", "IPython.display"})

    def test_embedded_figures(self):
        figures = []
        for cell in self.code:
            for out in cell["outputs"]:
                self.assertIn(out["output_type"], ("display_data", "stream"))
                data = out.get("data", {})
                self.assertLessEqual(set(data), {"text/plain", "text/markdown", "image/png"})
                if "image/png" in data:
                    image = base64.b64decode("".join(data["image/png"]))
                    self.assertEqual(image[:8], b"\x89PNG\r\n\x1a\n")
                    self.assertGreaterEqual(int.from_bytes(image[16:20], "big"), 900)
                    self.assertGreaterEqual(int.from_bytes(image[20:24], "big"), 300)
                    figures.append(cell["id"])
        self.assertEqual(figures, ["loss-curves", "error-chart"])

    def test_observations_and_error_table(self):
        tables = {}
        for cell in self.code:
            for output in cell["outputs"]:
                body = output.get("data", {}).get("text/markdown")
                if body:
                    rows = "".join(body).strip().splitlines()[2:]
                    tables[cell["id"]] = [
                        tuple(s.strip() for s in r.strip("|").split("|")) for r in rows
                    ]
        self.assertEqual(set(tables), {"readings", "comparison"})
        readings = tables["readings"]
        self.assertEqual(len(readings), 7)
        self.assertEqual(sum(int(r[-1]) for r in readings), 11)
        self.assertEqual(readings[4], ("5", "A", "7", "Offline", "8", "2"))
        self.assertEqual(readings[-1], ("7", "B", "0", "1000", "1000", "0"))
        self.assertEqual(tables["comparison"], [
            ("Main only", "0%", "0%", "6.00", "10.00", "16.0"),
            ("Always share equally", "50%", "50%", "6.00", "2.00", "8.0"),
            ("Fit and score together", "35%", "35%", "2.64", "3.56", "6.2"),
            ("Fit on the other batch", "75%", "25%", "18.00", "5.00", "23.0"),
        ])


class ScheduleBlendTests(unittest.TestCase):
    """Recover the validation curve from aggregate, rounded scores alone."""

    def test_schedule_curve_and_upper_bound(self):
        root = Path(__file__).resolve().parents[1]
        rows = json.loads((root / "docs/data/results.json").read_text(encoding="utf-8"))
        item, = [r for r in rows if r["id"] == "delay-09"]
        self.assertEqual(item["foldLabels"], ["Nearest", "Second", "Middle", "Fourth", "Outermost"])
        tab, ridge = item["models"]
        blend, = item["blends"]
        self.assertEqual(blend["method"], "10% TabRivet and 90% Scikit-learn in Rust")
        self.assertTrue(blend["validationOnly"])
        sizes = (1198, 1232, 1184, 1191, 1195)
        self.assertEqual(sum(sizes), 6000)

        def coefficients(main, other, mixed):
            # MSE(t) = c + b t + a t². The observed weights are 0, 1 and 0.1.
            a = (0.9 * main + 0.1 * other - mixed) / 0.09
            b = other - main - a
            self.assertGreater(a, 0)
            self.assertAlmostEqual(main + b * 0.1 + a * 0.01, mixed)
            return a, b

        summaries = []
        for m, t, h in zip(ridge["scores"], tab["scores"], blend["scores"], strict=True):
            a, b = coefficients(m * m, t * t, h * h)
            # Relax the upper limit of one to bound even a hindsight improvement.
            best = m * m - min(0.0, b) ** 2 / (4 * a)
            summaries.append((a, b, m - best ** 0.5))
        self.assertEqual([b < 0 for _, b, _ in summaries], [False] * 4 + [True])
        self.assertLess(sum(gain for _, _, gain in summaries) / 5, 0.000023)

        def pooled(report):
            weighted = zip(report["scores"], sizes, strict=True)
            return sum(score * score * n for score, n in weighted) / sum(sizes)

        a, b = coefficients(pooled(ridge), pooled(tab), pooled(blend))
        self.assertGreater(b, 0)
        self.assertAlmostEqual(a, 0.00788379, places=8)
        self.assertAlmostEqual(b, 0.00544796, places=8)
        story = (root / "docs/journal.html").read_text(encoding="utf-8")
        self.assertIn(f"{b:.8f}w + {a:.8f}w²", story)
        for report in (ridge, blend):
            self.assertIn(f"{pooled(report) ** 0.5:.6f}", story)
