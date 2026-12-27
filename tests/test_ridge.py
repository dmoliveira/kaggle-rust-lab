"""Check the Ridge study without executing Cargo or reading any real data."""
import itertools
import json
import math
import unittest

from scripts import check_ridge as ridge


class RidgeStudy(unittest.TestCase):
    def test_harness_rejects_unrelated_or_partial_failures(self):
        for serde in (True, False):
            names = ridge.FAILURES | ridge.CONTROLS
            if not serde:
                names = names - ridge.SERDE
            for patched in (True, False):
                lines = [
                    f"test {key} ... {'FAILED' if key in ridge.FAILURES and not patched else 'ok'}"
                    for key in sorted(names)
                ]
                output = "\n".join(lines)
                status = 0 if patched else 101
                passed = len(names) if patched else len(names & ridge.CONTROLS)
                self.assertEqual(ridge.verify(output, status, patched, serde), (passed, len(names)))
                for text, code in [
                    (output, 101 - status), (output, 1), ("compiler error", 101),
                    ("\n".join(lines[:-1]), status), (output + "\n" + lines[0], status),
                    (output.replace("... ok", "... ignored", 1), status),
                    (output.replace("... ok", "... FAILED", 1), status),
                ]:
                    with self.assertRaises(ValueError):
                        ridge.verify(text, code, patched, serde)

    def test_single_file_patch_and_fixture(self):
        paths = [s for s in ridge.PATCH.read_text().splitlines() if s.startswith(("--- ", "+++ "))]
        self.assertEqual(paths, ["--- a/src/linear_model.rs", "+++ b/src/linear_model.rs"])
        fixture = ridge.FIXTURE.read_text()
        self.assertEqual(fixture.count("#[test]"), len(ridge.FAILURES | ridge.CONTROLS))
        for name in ridge.FAILURES | ridge.CONTROLS:
            self.assertIn(f"fn {name}()", fixture)
        self.assertNotRegex(fixture, r"include_bytes!|std::(fs|process)|/Volumes/|\.csv")
        self.assertEqual(ridge.digest(ridge.PATCH), "2305a1548c3689279e1eac985946d40976017fb3d202d270dcae462d42309ee4")
        self.assertEqual(ridge.digest(ridge.FIXTURE), "036a80cf9056c78f8c3a926e63ef35d64ad264edcc5b23b0b1ab069675451e44")

    def test_recorded_trials(self):
        report = json.loads(ridge.PATCH.with_name("measurements.json").read_text())
        self.assertEqual(report["sha256"], {
            "source": ridge.PINNED, "patched": ridge.CHANGED, "patch": ridge.digest(ridge.PATCH),
            "tests": ridge.digest(ridge.FIXTURE), "probe": ridge.digest(ridge.PROBE),
        })
        self.assertEqual([report[k] for k in ("rows", "trials", "repeats", "rayon_threads")],
                         [16384, 16, 4, 1])
        self.assertEqual(report["features"], {"ordinary": 16, "narrow": 1, "translated": 16})
        required = set(itertools.product(("original", "candidate"), range(4), ridge.SHAPES, range(1, 17)))
        for obs in report["observations"]:
            key = tuple(obs[k] for k in ("variant", "round", "case", "trial"))
            self.assertIn(key, required)
            required.remove(key)
            self.assertGreater(obs["nanos"], 0)
            expected = 1 / 3 if key[0] == "original" and key[2] == "translated" else 0.5
            self.assertTrue(math.isclose(obs["slope"], expected, rel_tol=0, abs_tol=1e-12))
        self.assertFalse(required)
