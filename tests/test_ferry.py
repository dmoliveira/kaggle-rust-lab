"""Keep the illustrated notebook, formula and fixed example together."""
import ast
import base64
import json
import struct
import unittest
from fractions import Fraction as F
from hashlib import sha256
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"
PAGE = (DOCS / "ferry.html").read_text()


class Ferry(unittest.TestCase):
    def test_note(self):
        for asset in ("lab.css", "ferry.css", "ferry.js"):
            name = "assets/" + asset
            stamp = sha256((DOCS / name).read_bytes()).hexdigest()[:12]
            self.assertIn(name + "?v=" + stamp, PAGE)
        self.assertIn("reproductions/ferry.ipynb", PAGE)
        self.assertIn("reproductions/checks/ferry.rs", PAGE)
        self.assertIn("issues/994", PAGE)
        self.assertIn("ferry.html", (DOCS / "journal.html").read_text())
        self.assertIn("ferry.ipynb", (ROOT / "README.md").read_text())
        self.assertIn("The four invented crossings", (ROOT / "reproductions/checks/ferry.rs").read_text())
        self.assertIn('id="feed-controls" hidden', PAGE)

    def test_fractions_and_decisions(self):
        def share(k):
            return (F(8, 100) + k) / (F(16, 100) + F(3, 2) * k)

        def late(s):
            return F(1, 10) + F(7, 10) * s

        for i in range(65):
            s = share(F(i, 100))
            self.assertEqual(late(s) >= F(1, 2), i >= 8)
            self.assertEqual(late(s) + late(1 - s), F(9, 10))
        self.assertEqual(late(share(F(8, 100))), F(1, 2))
        target = share(F(16, 100))
        self.assertEqual(target, F(3, 5))
        self.assertEqual(late(target), F(52, 100))
        self.assertEqual(late(1 - target), F(38, 100))
        self.assertIn('id="trip-score">52.0%', PAGE)
        self.assertIn('id="extra-sky-value">38.0%', PAGE)
        self.assertIn('id="original-value">45.0%', PAGE)

    def test_notebook(self):
        data = json.loads((ROOT / "reproductions/ferry.ipynb").read_bytes())
        cells = data["cells"]
        self.assertEqual(len(cells), len({c["id"] for c in cells}))
        self.assertTrue("".join(cells[0]["source"]).startswith("# One forecast, two votes"))
        self.assertIn("What we learned", "".join(cells[-1]["source"]))
        code = [c for c in cells if c["cell_type"] == "code"]
        self.assertEqual([c["execution_count"] for c in code], list(range(1, 8)))
        displays = {}
        text = []
        for c in code:
            tree = ast.parse("".join(c["source"]))
            for item in tree.body:
                if isinstance(item, ast.ImportFrom):
                    self.assertIn(item.module.split(".")[0], ["html", "io", "IPython", "matplotlib"])
                if isinstance(item, ast.Import):
                    self.assertTrue(all(name.name in {"matplotlib", "numpy"} for name in item.names))
            for out in c["outputs"]:
                if out["output_type"] == "stream":
                    self.assertEqual(out["name"], "stdout")
                    text.append("".join(out["text"]))
                else:
                    self.assertEqual(out["output_type"], "display_data")
                    displays[c["id"]] = out["data"]
        self.assertIn("A conflicting copy was rejected", "".join(text))
        self.assertEqual("".join(text).count("45.0%  Depart"), 3)
        for k in ["setup", "scenarios", "sweep"]:
            html = "".join(displays[k]["text/html"])
            self.assertIn("<table>", html)
            self.assertNotIn("<script", html)
            if k == "scenarios":
                for value in ["52.0%", "45.0%", "38.0%", "0.0916", "Hold", "Depart"]:
                    self.assertIn(value, html)
        for k in ["decision-chart", "sensitivity-chart"]:
            png = base64.b64decode("".join(displays[k]["image/png"]))
            self.assertEqual(png[:8], b"\x89PNG\r\n\x1a\n")
            width, height = struct.unpack(">II", png[16:24])
            self.assertGreaterEqual(width, 1100)
            self.assertGreaterEqual(height, 500)
