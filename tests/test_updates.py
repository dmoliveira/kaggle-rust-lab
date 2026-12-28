"""Exercise the merged library runner without network or Rust dependencies."""

import contextlib
import io
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import verify_updates as runner


class MergedLibraryTests(unittest.TestCase):
    def test_preparation_copies_only_the_expected_public_files(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            sources = {k: None for k in runner.PINS}
            with patch.object(runner, "prepare") as checkout:
                app = runner.install(root, sources)
            self.assertEqual(len(checkout.call_args_list), 2)
            docs = (runner.EXAMPLES / "README.md").read_text()
            for code, revision in runner.PINS.items():
                self.assertRegex(revision, r"^[a-f0-9]{40}$")
                self.assertIn(revision, docs)
                checkout.assert_any_call(code, {"revision": revision}, root / "pinned" / code.lower(), None)
            paths = {p.relative_to(app).as_posix() for p in app.rglob("*") if p.is_file()}
            wanted = {
                "Cargo.toml", "Cargo.lock", "src/bin/group_replay.rs",
                "src/bin/stop_replay.rs", "src/bin/module_replay.rs", "src/bin/device_replay.rs",
                "src/bin/resample_replay.rs", "src/bin/source_replay.rs", "src/bin/support_replay.rs",
                "src/bin/nested_replay.rs",
            }
            self.assertEqual(paths, wanted)
            for path in paths:
                self.assertEqual((app / path).read_bytes(), (runner.EXAMPLES / "updates" / path).read_bytes())

    def test_article_matches_each_seed_and_rejects_a_changed_assignment(self):
        rows = runner.article_assignments()
        self.assertEqual(len(rows), 128)
        for i, row in enumerate(rows):
            lib, seed, plan = row.split()
            self.assertEqual((lib, int(seed)), (("tr", "sk")[i % 2], i // 2))
            self.assertEqual(sorted(plan[:5]), list("01234"))
            self.assertEqual(sorted(plan), sorted("01234" * 4))
        with contextlib.redirect_stdout(io.StringIO()):
            runner.compare_assignments("\n".join(rows))
        rows[-1] = rows[-2]
        with self.assertRaisesRegex(ValueError, "Published group"):
            runner.compare_assignments("\n".join(rows))

    def test_offline_requires_both_paths_before_any_checkout(self):
        with patch.object(runner, "prepare") as checkout, contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit) as error:
                runner.main(["--tr", ".", "--offline"])
            self.assertEqual(error.exception.code, 2)
            checkout.assert_not_called()

    def test_numerical_examples_can_run_alone(self):
        with patch.object(runner, "prepare"), patch.object(runner.subprocess, "run") as run:
            runner.main(["--modules-only", "--tr", ".", "--sk", ".", "--offline"])
        build, examples = run.call_args_list
        self.assertIn("--locked", build.args[0])
        self.assertIn("--offline", build.args[0])
        target = build.args[0].index("--bin")
        self.assertEqual(build.args[0][target + 1], "module_replay")
        self.assertNotIn("--bins", build.args[0])
        self.assertEqual(examples.args[0][0].stem, "module_replay")
        self.assertTrue(examples.kwargs["check"])
        self.assertFalse(examples.kwargs["cwd"].exists())

    def test_select_an_example_keeps_the_same_checks(self):
        for key in runner.BINARIES:
            with self.subTest(key=key), patch.object(runner, "prepare"), patch.object(
                runner.subprocess, "run"
            ) as run, patch.object(runner, "compare_assignments") as article:
                runner.main(["--example", key])
                build, example, *other = run.call_args_list
                self.assertEqual(build.args[0][-2:], ["--bin", key])
                self.assertEqual(example.args[0][0].stem, key)
                self.assertEqual(len(example.args[0]), 2 if key == "stop_replay" else 1)
                self.assertTrue(all(call.kwargs["check"] for call in run.call_args_list))
                self.assertEqual(len(other), int(key == "group_replay"))
                self.assertEqual(article.called, key == "group_replay")
                self.assertFalse(example.kwargs["cwd"].exists())

    def test_example_allowlist_precedes_checkout(self):
        with patch.object(runner, "prepare") as checkout, contextlib.redirect_stderr(io.StringIO()):
            for argv in [["--example", "../other"], ["--modules-only", "--example", "source_replay"]]:
                with self.assertRaises(SystemExit):
                    runner.main(argv)
            checkout.assert_not_called()

    def test_failure_propagates_and_cleans_staging_directory(self):
        with patch.object(runner, "prepare"), patch.object(runner.subprocess, "run") as run:
            run.side_effect = [None, None, RuntimeError("synthetic assertion")]
            with self.assertRaisesRegex(RuntimeError, "synthetic assertion"):
                runner.main(["--tr", ".", "--sk", ".", "--offline"])
        build, group, stop = run.call_args_list
        self.assertIn("--locked", build.args[0])
        self.assertIn("--offline", build.args[0])
        self.assertEqual(group.args[0][0].stem, "group_replay")
        self.assertEqual(stop.args[0][0].stem, "stop_replay")
        self.assertTrue(all(call.kwargs["check"] for call in [build, group, stop]))
        self.assertFalse(stop.args[0][1].parent.exists())
