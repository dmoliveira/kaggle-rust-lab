"""The synthetic revision checks must not edit library worktrees."""

from contextlib import redirect_stderr
from io import StringIO
import hashlib
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from scripts import verify_extensions as runner


class ExtensionTests(unittest.TestCase):
    def test_exact_packages(self):
        with TemporaryDirectory() as temp, patch.object(runner, "prepare") as fetch:
            root = Path(temp)
            packages = runner.assemble(root, list(runner.EXPERIMENTS), {"SK": None, "TR": None})
            self.assertEqual(fetch.call_count, 3)
            for key, revision in runner.REVISIONS.items():
                self.assertRegex(revision, r"^[0-9a-f]{40}$")
                self.assertIn(revision, (runner.EXAMPLES / "README.md").read_text())
                fetch.assert_any_call(key[:2].upper(), {"revision": revision}, root / key, None)
            for name, package in packages.items():
                manifest = (package / "Cargo.toml").read_text()
                self.assertIn("../sk773", manifest)
                self.assertIn("../" + runner.EXPERIMENTS[name], manifest)
                self.assertNotIn("../pinned/", manifest)
                self.assertEqual((package / "Cargo.lock").read_bytes(),
                                 (runner.EXAMPLES / "updates" / "Cargo.lock").read_bytes())
                self.assertEqual((package / "src" / "bin" / (name + ".rs")).read_bytes(),
                                 (runner.EXAMPLES / "previews" / (name + ".rs")).read_bytes())

    def test_merged_sources_share_one_pair(self):
        with TemporaryDirectory() as temp, patch.object(runner, "prepare") as fetch:
            root = Path(temp)
            packages = runner.assemble(root, list(runner.EXPERIMENTS), {"SK": None, "TR": None}, merged=True)
            self.assertEqual(fetch.call_count, 2)
            self.assertEqual(len(set(packages.values())), 1)
            for key, sha in runner.MERGED.items():
                self.assertRegex(sha, r"^[0-9a-f]{40}$")
                self.assertIn(sha, (runner.EXAMPLES / "README.md").read_text())
                fetch.assert_any_call(key[:2].upper(), {"revision": sha}, root / key, None)
            for name, path in packages.items():
                self.assertIn("../skMerged", (path / "Cargo.toml").read_text())
                self.assertIn("../trMerged", (path / "Cargo.toml").read_text())
                self.assertEqual((path / "src" / "bin" / (name + ".rs")).read_bytes(),
                                 (runner.EXAMPLES / "previews" / (name + ".rs")).read_bytes())

    def test_merged_single_cli_stays_pinned(self):
        with patch.object(runner, "prepare") as fetch, patch.object(runner.subprocess, "run") as run:
            runner.main(["--merged", "--example", "coverage"])
            self.assertEqual({call.args[1]["revision"] for call in fetch.call_args_list}, set(runner.MERGED.values()))
            run.assert_called_once()
            self.assertFalse(run.call_args.kwargs["cwd"].exists())

    def test_single_program_uses_only_its_pair(self):
        for name in runner.EXPERIMENTS:
            with patch.object(runner, "prepare") as fetch, patch.object(runner.subprocess, "run") as run:
                runner.main(["--offline", "--sk", ".", "--tr", ".", "--example", name])
                self.assertEqual(fetch.call_count, 2)
                run.assert_called_once()
                args, opts = run.call_args
                cmd = args[0]
                self.assertEqual(cmd[cmd.index("--bin") + 1], name)
                self.assertIn("--locked", cmd)
                self.assertIn("--offline", cmd)
                self.assertTrue(opts["check"])
                self.assertEqual("--" in cmd, name == "tabrivet")
                self.assertFalse(opts["cwd"].exists())
                self.assertFalse(Path(opts["env"]["CARGO_TARGET_DIR"]).exists())

    def test_invalid_request_never_reaches_git(self):
        with patch.object(runner, "prepare") as fetch, redirect_stderr(StringIO()):
            for argv in [["--offline"], ["--example", "../unknown"]]:
                with self.assertRaises(SystemExit):
                    runner.main(argv)
            with self.assertRaises(ValueError):
                runner.assemble(Path("."), ["unknown"], {})
            fetch.assert_not_called()

    def test_crossfit_has_both_fold_apis_and_temporary_output(self):
        with patch.object(runner, "prepare") as fetch, patch.object(runner.subprocess, "run") as run:
            runner.main(["--example", "crossfit"])
            self.assertEqual({q.args[1]["revision"] for q in fetch.call_args_list}, set(runner.NESTING.values()))
            for commit in runner.NESTING.values():
                self.assertRegex(commit, r"^[0-9a-f]{40}$")
                self.assertIn(commit, (runner.EXAMPLES / "README.md").read_text())
            cmd = run.call_args.args[0]
            self.assertEqual(cmd[cmd.index("--bin") + 1], "crossfit")
            self.assertEqual(cmd[-2], "--")
            self.assertEqual(Path(cmd[-1]).parent, run.call_args.kwargs["cwd"].parent)
            self.assertFalse(run.call_args.kwargs["cwd"].exists())

    def test_reject_mixed_nesting_pins_before_fetch(self):
        with patch.object(runner, "prepare") as fetch, redirect_stderr(StringIO()):
            with self.assertRaises(SystemExit):
                runner.main(["--example", "crossfit", "--merged"])
            with self.assertRaises(ValueError):
                runner.assemble(Path("."), ["crossfit", "coverage"], {})
            fetch.assert_not_called()

    def test_paired_pins_and_lock(self):
        with TemporaryDirectory() as temp, patch.object(runner, "prepare") as fetch:
            root = Path(temp)
            app = runner.assemble(root, ["paired"], {"TR": None, "SK": None})["paired"]
            self.assertEqual({q.args[1]["revision"] for q in fetch.call_args_list}, set(runner.PAIRED.values()))
            for key, commit in runner.PAIRED.items():
                self.assertIn(commit, (runner.EXAMPLES / "README.md").read_text())
                self.assertIn("../" + key, (app / "Cargo.toml").read_text())
            original = (runner.EXAMPLES / "updates" / "Cargo.lock").read_bytes()
            altered = (app / "Cargo.lock").read_bytes()
            self.assertEqual(altered.count(b' "num-bigint",'), original.count(b' "num-bigint",') + 1)
            self.assertEqual(altered, runner.paired_lock(original))
            self.assertEqual((app / "src/bin/paired.rs").read_bytes(),
                             (runner.EXAMPLES / "previews/paired.rs").read_bytes())
            for modified in (b"", altered, original + b"# changed\n"):
                with self.assertRaises(ValueError):
                    runner.paired_lock(modified)

    def test_paired_is_standalone(self):
        with patch.object(runner, "prepare") as fetch, patch.object(runner.subprocess, "run") as run:
            with redirect_stderr(StringIO()), self.assertRaises(SystemExit):
                runner.main(["--example", "paired", "--merged"])
            with self.assertRaises(ValueError):
                runner.assemble(Path("."), ["crossfit", "paired"], {})
            fetch.assert_not_called()
            runner.main(["--example", "paired", "--offline", "--tr", ".", "--sk", "."])
            self.assertEqual(run.call_count, 1)
            self.assertEqual(fetch.call_count, 2)
            cmd = run.call_args.args[0]
            self.assertEqual(cmd[cmd.index("--bin") + 1], "paired")
            self.assertTrue({"--locked", "--offline"}.issubset(cmd))
            self.assertNotIn("--", cmd)
            self.assertFalse(run.call_args.kwargs["cwd"].exists())

    def test_counts_and_vocabularies(self):
        for name in ("auc_draws", "vocabulary", "budgets", "balanced", "precision_draws", "fixed_recall", *runner.RANKING_EXAMPLES, *runner.STANDALONE):
            with self.subTest(name=name), patch.object(runner, "prepare") as fetch, \
                    patch.object(runner.subprocess, "run") as run:
                with redirect_stderr(StringIO()), self.assertRaises(SystemExit):
                    runner.main(["--example", name, "--merged"])
                fetch.assert_not_called()

                def inspect_build(cmd, *, cwd, **kwargs):
                    self.assertEqual(cmd[cmd.index("--bin") + 1], name)
                    self.assertEqual("--" in cmd, name in {"vocabulary", "budgets", "crossed"})
                    if name in {"vocabulary", "budgets", "crossed"}:
                        self.assertEqual(Path(cmd[-1]), cwd.parent / "invented")
                        self.assertFalse(Path(cmd[-1]).exists())
                    self.assertEqual((cwd / f"src/bin/{name}.rs").read_bytes(),
                                     (runner.EXAMPLES / f"previews/{name}.rs").read_bytes())
                    lock = (cwd / "Cargo.lock").read_bytes()
                    if name in runner.STANDALONE:
                        self.assertEqual(lock, (runner.EXAMPLES / "previews/budgets.lock").read_bytes())
                        pins = {"references": ("sk815", "tr51"), "rechecks": ("sk817", "tr63"),
                                "transfers": ("sk820", "tr64")}
                        for pin in pins[name]:
                            self.assertIn("../" + pin, (cwd / "Cargo.toml").read_text())
                        self.assertEqual([p.stem for p in (cwd / "src/bin").iterdir()], [name])
                    elif name in runner.RANKING_EXAMPLES:
                        self.assertEqual(lock, (runner.EXAMPLES / "previews/budgets.lock").read_bytes())
                        self.assertIn("../sk806", (cwd / "Cargo.toml").read_text())
                        self.assertIn("../tr51", (cwd / "Cargo.toml").read_text())
                        module = cwd / "src/bin/precision_draws.rs"
                        if name == "fixed_precision":
                            self.assertEqual(module.read_bytes(),
                                             (runner.EXAMPLES / "previews/precision_draws.rs").read_bytes())
                        else:
                            self.assertFalse(module.exists())
                    elif name in runner.RECENT_EXAMPLES:
                        self.assertEqual(hashlib.sha256(lock).hexdigest(),
                                         "c3a346aab77e93b139899b0f6a3ed29d7d10b4917bdd3139587f681915807082")
                        self.assertIn(b' "same-file",', lock)
                        expected_sk = "../sk800" if name == "fixed_recall" else "../sk793"
                        self.assertIn(expected_sk, (cwd / "Cargo.toml").read_text())
                        self.assertIn("../tr49", (cwd / "Cargo.toml").read_text())
                    else:
                        original = (runner.EXAMPLES / "updates/Cargo.lock").read_bytes()
                        self.assertEqual(lock, runner.paired_lock(original))

                run.side_effect = inspect_build
                runner.main(["--example", name, "--offline", "--tr", ".", "--sk", "."])
                revisions = runner.BUDGETS if name in runner.RECENT_EXAMPLES else runner.PAIRED
                if name == "fixed_recall":
                    revisions = runner.RECALL
                if name in runner.RANKING_EXAMPLES:
                    revisions = runner.RANKING
                if name in runner.STANDALONE:
                    revisions = {"references": runner.REFERENCES, "rechecks": runner.RECHECKS,
                                 "transfers": runner.TRANSFERS}[name]
                self.assertEqual({q.args[1]["revision"] for q in fetch.call_args_list}, set(revisions.values()))
                for pin in revisions.values():
                    self.assertRegex(pin, r"^[0-9a-f]{40}$")
                    self.assertIn(pin, (runner.EXAMPLES / "README.md").read_text())
                self.assertEqual(run.call_count, 1)
                self.assertFalse(run.call_args.kwargs["cwd"].exists())

    def test_different_generations_cannot_share_build(self):
        with patch.object(runner, "prepare") as fetch:
            for other in ("paired", "vocabulary", "auc_draws", "coverage", *runner.STANDALONE):
                with self.subTest(other=other), self.assertRaises(ValueError):
                    runner.assemble(Path("."), ["budgets", other], {})
            fetch.assert_not_called()

    def test_failed_build_cleans_directory(self):
        with patch.object(runner, "prepare"), patch.object(runner.subprocess, "run", side_effect=RuntimeError) as run:
            with self.assertRaises(RuntimeError):
                runner.main([])
            self.assertFalse(run.call_args.kwargs["cwd"].exists())
