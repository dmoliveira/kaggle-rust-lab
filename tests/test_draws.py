"""Protect the executed example and its links to the independent checks."""
import base64
import hashlib
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class TestDraws(unittest.TestCase):
    def test_routes(self):
        page = (ROOT / "docs/draws.html").read_text()
        for name in ["lab.css", "draws.css", "draws.js"]:
            asset = ROOT / "docs/assets" / name
            version = hashlib.sha256(asset.read_bytes()).hexdigest()[:12]
            self.assertIn(f"assets/{name}?v={version}", page)
        for path in ["reproductions/draws.ipynb", "reproductions/checks/draws_library.rs"]:
            self.assertTrue((ROOT / path).is_file())
            self.assertIn(path, page)
        self.assertIn("draws.html", (ROOT / "docs/journal.html").read_text())

    def test_executed_notebook(self):
        cells = json.loads((ROOT / "reproductions/draws.ipynb").read_bytes())["cells"]
        code = [c for c in cells if c["cell_type"] == "code"]
        self.assertEqual([c["execution_count"] for c in code], list(range(1, 8)))
        text, figures, tables = [], [], []
        for cell in code:
            for o in cell["outputs"]:
                if o["output_type"] == "stream":
                    self.assertEqual(o["name"], "stdout")
                    text.extend(o["text"])
                    continue
                self.assertEqual(o["output_type"], "display_data")
                data = o["data"]
                self.assertLessEqual(data.keys(), {"image/png", "text/html", "text/plain"})
                if "image/png" in data:
                    self.assertTrue(base64.b64decode("".join(data["image/png"])).startswith(b"\x89PNG"))
                    figures.append(cell["id"])
                if "text/html" in data:
                    markup = "".join(data["text/html"])
                    self.assertNotIn("<script", markup.lower())
                    self.assertIn("<table", markup)
                    tables.append(cell["id"])
        self.assertEqual(figures, ["distance", "distribution"])
        self.assertEqual(tables, ["setup", "score", "frequencies"])
        self.assertIn("15,228 exact matches", "".join(text))
        self.assertIn("median of the defined gains 4/7259", "".join(text))
