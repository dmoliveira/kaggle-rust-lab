"""Check the journal using uniform inclusion over every tied selection."""
from fractions import Fraction
from itertools import combinations
from pathlib import Path
import re
import unittest


class ErrorShare(unittest.TestCase):
    def test_all_cutoffs(self):
        docs = Path(__file__).resolve().parents[1] / "docs"
        text = (docs / "journal.html").read_text()
        article = text.split('<section id="error-share">')[1].split("</section>")[0]
        css = (docs / "assets/evidence.css").read_text()
        y, p = [0, 20, 30, 4, 1], [4, 23, 27, 5, 1]
        loss = [(b-a)**2 for a, b in zip(y, p)]
        panels = article.split('<div class="share-case pick-')[1:]
        self.assertEqual(len(panels), len(y))
        for k, panel in enumerate(panels, 1):
            with self.subTest(size=k):
                def selection(key):
                    groups = list(combinations(range(len(y)), k))
                    score = [sum(key[i] for i in group) for group in groups]
                    ties = [g for g, s in zip(groups, score) if s == max(score)]
                    return [Fraction(sum(i in g for g in ties), len(ties)) for i in range(len(y))]
                a, b = selection(loss), selection(y)
                values = [100*float(sum(w*e for w, e in zip(q, loss))/sum(loss)) for q in (a, b)]
                self.assertIn(f"#share-{k}:checked ~ .pick-{k}", css)
                self.assertEqual(re.findall(r"<strong>([\d.]+)%</strong>", panel),
                                 [f"{v:.1f}" for v in values])
                self.assertEqual(re.findall(r"width:([\d.]+)%", panel),
                                 [f"{v:.4f}" for v in values])
                overlap = sum(min(u,v) for u, v in zip(a, b))
                self.assertIn(f"Overlap</span><strong>{overlap} of {k}", panel)
