"""Check the portable notebook without installing a plotting runtime on CI."""

import ast
import base64
import json
import unittest
from pathlib import Path


class TicketNotebookTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        file = Path(__file__).resolve().parents[1] / "reproductions/tickets.ipynb"
        cls.book = json.loads(file.read_text(encoding="utf-8"))
        cls.cells = cls.book["cells"]
        cls.code = [cell for cell in cls.cells if cell["cell_type"] == "code"]

    def test_readable_order_and_outputs(self):
        self.assertEqual(self.book["nbformat"], 4)
        self.assertEqual(self.book["metadata"]["kernelspec"]["name"], "python3")
        self.assertEqual(len(set(c["id"] for c in self.cells)), len(self.cells))
        self.assertTrue(self.cells[0]["source"][0].startswith("# Three scans"))
        self.assertEqual(self.cells[-1]["id"], "conclusion")
        self.assertEqual([c["execution_count"] for c in self.code], list(range(1, 7)))
        self.assertIn("Passed all 90 settings", "".join(self.code[-1]["outputs"][-1]["text"]))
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
        self.assertEqual(figures, ["crew-map", "lines"])
