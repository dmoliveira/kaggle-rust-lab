"""Verify the reader-facing example without running a notebook or loading audio."""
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
PAGE = (DOCS / "takes.html").read_text()


class SoundCheck(unittest.TestCase):
    def test_reader_paths(self):
        for asset in ("lab.css", "takes.css", "takes.js"):
            name = "assets/" + asset
            stamp = sha256((DOCS / name).read_bytes()).hexdigest()[:12]
            self.assertIn(name + "?v=" + stamp, PAGE)
        for target in ("reproductions/takes.ipynb", "reproductions/checks/takes.rs",
                       "issues/1005", "pull/999", 'id="take-controls" hidden'):
            self.assertIn(target, PAGE)
        self.assertIn("takes.html", (DOCS / "journal.html").read_text())
        self.assertIn("takes.ipynb", (ROOT / "README.md").read_text())
        self.assertIn("## Which recorders appear in both takes?", (ROOT / "reproductions/README.md").read_text())
        self.assertIn("takes_compare.js", (ROOT / "reproductions/README.md").read_text())

    def test_default_calculation_and_tie(self):
        high, low = F(9, 10), F(1, 10)
        a, b = (5 * high + low) / 6, (5 * low + high) / 6
        self.assertEqual(a / (a + b), F(23, 30))
        self.assertEqual((9 * high + low) / 10, F(41, 50))
        for name, share in (("weighted", a / (a + b)), ("equal", a), ("paired", (high + low) / 2)):
            self.assertIn(f'id="{name}-share">{float(share):.3f}</strong>', PAGE)

    def test_executed_notebook(self):
        cells = json.loads((ROOT / "reproductions/takes.ipynb").read_bytes())["cells"]
        self.assertEqual(len(cells), len({c["id"] for c in cells}))
        self.assertTrue("".join(cells[0]["source"]).startswith("# The sound stayed the same"))
        self.assertIn("0.820", "".join(cells[-1]["source"]))
        code = [c for c in cells if c["cell_type"] == "code"]
        self.assertEqual([c["execution_count"] for c in code], list(range(1, 8)))
        result, figures, tables = [], {}, {}
        for c in code:
            for item in ast.walk(ast.parse("".join(c["source"]))):
                if isinstance(item, ast.ImportFrom):
                    self.assertIn(item.module.split(".")[0], ("html", "io", "IPython", "matplotlib"))
                if isinstance(item, ast.Import):
                    self.assertTrue(all(n.name in {"matplotlib", "numpy"} for n in item.names))
            for out in c["outputs"]:
                if out["output_type"] == "stream":
                    self.assertEqual(out["name"], "stdout")
                    result.append("".join(out["text"]))
                    continue
                self.assertEqual(out["output_type"], "display_data")
                data = out["data"]
                self.assertFalse({"application/javascript", "text/javascript"}.intersection(data))
                if "image/png" in data:
                    png = base64.b64decode("".join(data["image/png"]))
                    self.assertTrue(png.startswith(b"\x89PNG\r\n\x1a\n"))
                    figures[c["id"]] = struct.unpack(">II", png[16:24])
                else:
                    markup = "".join(data["text/html"])
                    self.assertIn("<table", markup)
                    self.assertNotIn("<script", markup.lower())
                    tables[c["id"]] = markup
        self.assertEqual(figures, {"equipment": (1584, 561), "grid": (1584, 820)})
        self.assertEqual(set(tables), {"setup", "methods", "cases"})
        for value in ("0.500", "0.767", "0.820"):
            self.assertIn(value, tables["cases"])
        self.assertIn("10 recorders", "".join(result))
        self.assertIn("81 settings × 3 rules checked", "".join(result))
