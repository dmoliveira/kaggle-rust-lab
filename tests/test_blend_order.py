"""Check each synthetic panel independently of its presentation."""
import math
from pathlib import Path
import re
import unittest


class BlendOrder(unittest.TestCase):
    def test_four_weights(self):
        docs = Path(__file__).resolve().parents[1] / "docs"
        page = (docs / "journal.html").read_text()
        sheet = (docs / "assets/evidence.css").read_text()
        for weight in (0, 10, 50, 100):
            with self.subTest(weight=weight):
                panel = page.split(f'blend-panel mix-{weight}">')[1].split("</fieldset>")[0].split('<div class="blend-panel')[0]
                self.assertIn(f"#mix-{weight}:checked ~ .mix-{weight}", sheet)
                self.assertIn(f'id="mix-{weight}"', page)
                a = [0.02, 0.51, 0.49, 0.98]
                b = [0.49, 0.4, 0.6, 0.51]
                scores = [x + (y-x)*weight/100 for x, y in zip(a, b)]
                observed = re.findall(r'<meter .*?value="(.*?)"', panel)
                self.assertEqual(len(observed), 4)
                for x, y in zip(scores, observed):
                    self.assertAlmostEqual(x, float(y))
                auc = sum(x > y for x in scores[2:] for y in scores[:2]) / 4
                actual = (0, 0, 1, 1)
                brier = sum((x-y)**2 for x, y in zip(scores, actual)) / 4
                loss = -sum(math.log(x) if y else math.log1p(-x)
                            for x, y in zip(scores, actual)) / 4
                self.assertEqual(re.findall(r'<strong>([0-9.]+)</strong>', panel),
                                 [f"{auc:.2f}", f"{brier:.6f}", f"{loss:.6f}"])
