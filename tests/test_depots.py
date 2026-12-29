"""Check the portable notebook without installing a plotting runtime on CI."""

import ast
import base64
import json
import unittest
from pathlib import Path


class DepotNotebookTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        file = Path(__file__).resolve().parents[1] / "reproductions/depots.ipynb"
        cls.book = json.loads(file.read_text(encoding="utf-8"))
        cls.cells = cls.book["cells"]
        cls.code = [cell for cell in cls.cells if cell["cell_type"] == "code"]

    def test_readable_order_and_outputs(self):
        self.assertEqual(self.book["nbformat"], 4)
        self.assertEqual(self.book["metadata"]["kernelspec"]["name"], "python3")
        self.assertEqual(len(set(c["id"] for c in self.cells)), len(self.cells))
        self.assertTrue(self.cells[0]["source"][0].startswith("# Which models"))
        self.assertEqual(self.cells[-1]["id"], "conclusion")
        self.assertEqual([c["execution_count"] for c in self.code], list(range(1, 7)))
        self.assertIn("Passed all 76 settings", "".join(self.code[-1]["outputs"][-1]["text"]))
        imports = set()
        for cell in self.code:
            tree = ast.parse("".join(cell["source"]))
            for node in ast.walk(tree):
                if isinstance(node, ast.Import):
                    imports.update(part.name for part in node.names)
                if isinstance(node, ast.ImportFrom):
                    imports.add(node.module)
        self.assertEqual(imports, {"math", "typing", "matplotlib.pyplot", "IPython.display"})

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
        self.assertEqual(figures, ["forecast-map", "support-plot"])

    def test_forecast_and_support_tables(self):
        tables = {}
        for cell in self.code:
            for output in cell["outputs"]:
                body = output.get("data", {}).get("text/markdown")
                if body:
                    rows = "".join(body).strip().splitlines()[2:]
                    tables[cell["id"]] = [
                        tuple(s.strip() for s in r.strip("|").split("|")) for r in rows
                    ]
        self.assertEqual(set(tables), {"choose", "evidence"})
        self.assertEqual(tables["choose"], [
            ("R1", "East", "6.00", "12.00", "1"),
            ("R2", "New", "9.00", "9.00", "3"),
            ("R3", "North", "8.00", "14.00", "1"),
            ("R4", "East", "9.00", "15.00", "1"),
        ])
        self.assertEqual(tables["evidence"], [
            ("A", "4", "3", "4 h", "Part + prior"),
            ("B", "2", "2", "4 h", "Part + prior"),
            ("C", "2", "1", "4 h", "Part + prior"),
            ("D", "1", "0", "4 h", "Prior only"),
            ("E", "0", "0", "4 h", "Prior only"),
        ])
