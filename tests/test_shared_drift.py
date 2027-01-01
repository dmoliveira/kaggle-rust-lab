"""Recompute the four sensor examples from individual squared errors."""
import math
from pathlib import Path
import re
import unittest


class SharedDrift(unittest.TestCase):
    def test_readings_and_display(self):
        docs = Path(__file__).resolve().parents[1] / "docs"
        page = (docs / "journal.html").read_text()
        section = page.split('<section id="shared-drift">')[1].split("</section>")[0]
        css = (docs / "assets/evidence.css").read_text()
        readings = [(8, 9, 2), (9, 8, 2), (11, 12, 8), (12, 11, 8)]

        def error(slope, shift):
            losses = [
                (5 + slope * (a + b + 2 * shift - 20) - y) ** 2
                for a, b, y in readings
            ]
            return math.sqrt(sum(losses) / len(losses))

        crossing = math.sqrt(2 / 3)
        self.assertAlmostEqual(error(.9, crossing), error(9 / 14, crossing))
        self.assertIn(f"{crossing:.4f}", section)
        panels = section.split('<div class="shift-score show-')[1:]
        self.assertEqual(len(panels), 4)
        for i, panel in enumerate(panels):
            with self.subTest(shift=i / 2):
                self.assertTrue(panel.startswith(f'{i}">'))
                self.assertIn(f"#drift-{i}:checked ~ .show-{i}", css)
                scores = [error(w, i / 2) for w in (.9, 9 / 14)]
                self.assertEqual(
                    re.findall(r"<strong>([\d.]+) RMSE</strong>", panel),
                    [f"{s:.3f}" for s in scores],
                )
                self.assertEqual(
                    re.findall(r'width:([\d.]+)%', panel),
                    [f"{100 * s / 3:.4f}" for s in scores],
                )
                winner = "Plain Ridge" if scores[0] < scores[1] else "The shared penalty"
                self.assertIn(f"{winner} wins by {abs(scores[0]-scores[1]):.3f}", panel)
