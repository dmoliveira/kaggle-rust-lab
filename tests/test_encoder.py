"""Verify the boundaries and failure detection of the SK-761 experiment."""
import itertools
import json
import unittest

from scripts import check_encoder as check


class EncoderExperiment(unittest.TestCase):
    def test_exact_test_set_and_status(self):
        def printed(failing):
            return "\n".join(
                f"test {name} ... {'FAILED' if name in failing else 'ok'}"
                for name in sorted(check.CASES)
            )

        base = printed(check.EXPECTED_FAILURES)
        candidate = printed(set())
        self.assertEqual(len(check.verify_cases(base, 101, False)), 7)
        self.assertEqual(check.verify_cases(candidate, 0, True), [])
        for lines, status, patched in [
            ("compilation failed", 101, False),
            ("", 0, True),
            (base, 0, False),
            (candidate, 0, False),
            (base, 101, True),
            (candidate + "\ntest issue_nan ... ok", 0, True),
            (candidate.replace("... ok", "... ignored", 1), 0, True),
            (printed({"binary_labels_unchanged"}), 101, False),
        ]:
            with self.assertRaises(ValueError):
                check.verify_cases(lines, status, patched)

    def test_fixture_scope(self):
        headings = [
            row for row in check.PATCH.read_text().splitlines()
            if row.startswith(("--- ", "+++ "))
        ]
        self.assertEqual(headings, ["--- a/" + str(check.SRC), "+++ b/" + str(check.SRC)])
        self.assertEqual(
            check.digest(check.PATCH),
            "2815f7c07fdadc41b6809b9605db7b1f9ade90c5ca17e01630186cc863047df1",
        )
        self.assertEqual(
            check.digest(check.FIXTURE),
            "3ebb118d45d4aacb5ae24f0f9a5ac11256f190d755e1c838e4a25e9e1589be95",
        )
        text = check.FIXTURE.read_text()
        self.assertEqual(text.count("#[test]"), len(check.CASES))
        for name in check.CASES:
            self.assertIn(f"fn {name}()", text)
        self.assertNotRegex(text, r"std::(fs|process)|include_bytes!|/Volumes/|\.csv")

    def test_published_measurements(self):
        folder = check.PATCH.parent
        report = json.loads((folder / "measurements.json").read_text())
        self.assertEqual(report["sha256"], {
            "source": check.PINNED,
            "patched": check.CHANGED,
            "tests": check.digest(check.FIXTURE),
            "patch": check.digest(check.PATCH),
            "probe": check.digest(folder / "probe.rs"),
        })
        self.assertEqual([report[k] for k in ("rows", "features", "repeats", "trials")],
                         [8192, 3, 4, 16])
        remaining = set(itertools.product(
            ("original", "candidate"), range(4), ("binary", "ordinary", "tiny"), range(1, 17)
        ))
        for row in report["observations"]:
            key = tuple(row[k] for k in ("variant", "round", "case", "trial"))
            self.assertIn(key, remaining)
            remaining.remove(key)
            self.assertGreater(row["nanos"], 0)
            self.assertEqual(row["mismatches"],
                             16384 if key[0] == "original" and key[2] == "tiny" else 0)
        self.assertFalse(remaining)
