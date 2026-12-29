"""Check the kit notebook with the standard library, including its rendered output."""

import ast
import base64
import struct
import json
import unittest
from pathlib import Path


class KitNotebookTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        path = Path(__file__).resolve().parents[1] / "reproductions/kits.ipynb"
        cls.book = json.loads(path.read_text(encoding="utf-8"))
        cls.cells = cls.book["cells"]
        cls.code = [cell for cell in cls.cells if cell["cell_type"] == "code"]
        cls.trees = {
            cell["id"]: ast.parse("".join(cell["source"])) for cell in cls.code
        }

        # Load the data and calculations without importing a display backend.
        definitions = []
        for tree in cls.trees.values():
            for node in tree.body:
                if isinstance(node, ast.ImportFrom) and node.module == "collections":
                    definitions.append(node)
                if isinstance(node, ast.Assign) and isinstance(node.targets[0], ast.Name):
                    if node.targets[0].id in {"KITS", "PARTS", "west_a"}:
                        definitions.append(node)
                if isinstance(node, ast.FunctionDef) and node.name != "table":
                    definitions.append(node)
        cls.api = {}
        module = ast.Module(body=definitions, type_ignores=[])
        exec(compile(module, str(path), "exec"), cls.api)

    def test_notebook_structure(self):
        self.assertEqual((self.book["nbformat"], self.book["nbformat_minor"]), (4, 5))
        self.assertEqual(self.book["metadata"]["kernelspec"]["name"], "python3")
        self.assertEqual(len({cell["id"] for cell in self.cells}), len(self.cells))
        self.assertEqual(self.cells[0]["source"][0].strip(), "# Can a kit count itself?")
        self.assertEqual(self.cells[-1]["id"], "conclusion")
        self.assertEqual(self.cells[-1]["cell_type"], "markdown")
        self.assertEqual(len(self.code), 7)
        for cell in self.cells:
            self.assertRegex(cell["id"], r"^[a-zA-Z0-9_-]{1,64}$")
            self.assertTrue(cell["source"])
            self.assertIn("metadata", cell)
        for cell in self.code:
            self.assertIn("execution_count", cell)
            self.assertIsInstance(cell["outputs"], list)
            self.assertFalse(any(out["output_type"] == "error" for out in cell["outputs"]))

    def test_plot_cells(self):
        plots = []
        for key, tree in self.trees.items():
            for node in ast.walk(tree):
                if isinstance(node, ast.Call) and ast.unparse(node.func) == "plt.show":
                    plots.append(key)
        self.assertEqual(plots, ["north-plot", "sweep-plot"])

        figures, tables = [], []
        for index, cell in enumerate(self.code, 1):
            self.assertEqual(cell["execution_count"], index)
            self.assertTrue(cell["outputs"])
            for output in cell["outputs"]:
                if output["output_type"] == "stream":
                    self.assertEqual(output["name"], "stdout")
                    continue
                self.assertEqual(output["output_type"], "display_data")
                data = output["data"]
                if "image/png" in data:
                    figures.append(cell["id"])
                    blob = base64.b64decode("".join(data["image/png"]))
                    self.assertTrue(blob.startswith(b"\x89PNG\r\n\x1a\n"))
                    self.assertTrue(blob.endswith(b"IEND\xaeB`\x82"))
                    width, height = struct.unpack(">II", blob[16:24])
                    self.assertGreater(width, 840)
                    self.assertGreater(height, 320)
                else:
                    html = "".join(data["text/html"]).lower()
                    self.assertIn("<table", html)
                    self.assertIn("<caption", html)
                    self.assertNotIn("<script", html)
                    tables.append(cell["id"])
        self.assertEqual(figures, plots)
        self.assertEqual(tables, ["setup", "line-counts", "kit-summary", "training-lookup"])

    def test_incorrect_slices_fail(self):
        rows = self.api["visits"](3)
        values, _ = self.api["line_features"](rows)
        for bad, features in [(rows, values[:-1]), (rows, values + [0]),
                              (rows[::-1], values), (rows + [("Other", "A", 1)], values + [2])]:
            with self.assertRaises(ValueError):
                self.api["summarize"](bad, features)
        offsets, summary = self.api["summarize"]([], [])
        self.assertEqual(offsets, [0] * 5)
        self.assertEqual(summary, [(0, 0, 0, 0)] * 4)

    def test_default_example(self):
        self.assertEqual(self.api["west_a"], 3)
        self.assertEqual(self.api["KITS"], ("North", "East", "South", "West"))
        self.assertEqual(self.api["PARTS"], {
            "A": "adapter", "B": "battery", "C": "cable", "D": "dial",
        })
        rows = self.api["visits"](3)
        self.assertEqual(rows, [
            ("North", "A", 2), ("North", "A", 1), ("South", "B", 1),
            ("West", "A", 3), ("West", "C", 0),
        ])
        self.assertEqual(self.api["line_features"](rows), ([3, 3, 0, 3, 0], [4, 5, 0, 3, 0]))
        self.api["verify"]()

    def test_every_setting(self):
        for units in range(10):
            with self.subTest(west_a=units):
                rows = self.api["visits"](units)
                outside, row_only = self.api["line_features"](rows)
                self.assertEqual(outside, [units, units, 0, 3, 0])
                self.assertEqual(row_only, [units + 1, units + 2, 0, 3, 0])
                self.assertEqual(self.api["summarize"](rows, outside), (
                    [0, 2, 2, 3, 5],
                    [(units, units, units, 2), (0, 0, 0, 0),
                     (0, 0, 0, 1), (0, 1.5, 3, 2)],
                ))
                self.assertEqual(self.api["lookup"](rows), {
                    "A": units + 3, "B": 1, "C": 0, "D": 0,
                })

    def test_other_lines_in_same_visit_are_excluded(self):
        rows = self.api["visits"](3)
        original, _ = self.api["line_features"](rows)
        for index, (kit, part, units) in enumerate(rows):
            changed = rows.copy()
            changed[index] = (kit, part, units + 1)
            revised, _ = self.api["line_features"](changed)
            expected = [
                value + int(other != kit and code == part)
                for value, (other, code, _) in zip(original, rows)
            ]
            self.assertEqual(revised, expected)

    def test_only_integer_settings_in_range(self):
        for value in (-1, 10, 2.5, "3", True):
            with self.assertRaises(ValueError):
                self.api["visits"](value)


if __name__ == "__main__":
    unittest.main()
