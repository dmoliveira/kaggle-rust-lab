"""The public reproduction kit can be validated without Cargo or network access."""

import contextlib
import io
import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import reproduce


class ReproductionTests(unittest.TestCase):
    def test_index_lists_every_issue_and_matches_sources(self):
        projects, cases = reproduce.manifest()
        self.assertTrue(
            {"TR-11", "SK-754", "TR-12", "SK-755", "TR-13", "SK-756", "TR-14", "SK-757", "TR-15", "SK-758"} <= set(cases)
        )
        out = io.StringIO()
        with (
            patch.object(reproduce, "prepare") as build,
            contextlib.redirect_stdout(out),
        ):
            self.assertEqual(reproduce.main(["--list"]), 0)
            build.assert_not_called()
        lines = out.getvalue().splitlines()
        self.assertEqual([line.split()[0] for line in lines], list(cases))
        readme = (reproduce.EXAMPLES.parent / "README.md").read_text()
        for key, line in zip(cases, lines):
            code, num = key.split("-")
            url = f"https://github.com/{projects[code]['repository']}/issues/{num}"
            self.assertIn(url, line)
            self.assertIn(url, readme)
            example = reproduce.EXAMPLES / (cases[key]["example"] + ".rs")
            text = example.read_text()
            self.assertIn("fn main()", text)
            self.assertNotRegex(text, r"/Volumes/|/Users/|\.parquet|include_bytes!|kaggle\.com")
            if key == "TR-18":
                # Two generated files. Rust's TempDir cleans up the directory on drop.
                self.assertEqual(
                    cases[key]["sha256"],
                    "a6bd90c19b3d58f6be1b45906e1de8bdb9e5f5da348b9748aebfe4aa12cf7465",
                )
                self.assertIn("let tmp = tempfile::tempdir().unwrap()", text)
                self.assertEqual(text.count("tmp.path().join("), 2)
                self.assertEqual(text.count("fs::write("), 2)
                self.assertNotIn("remove_dir_all", text)
                continue
            if key == "TR-14":
                # Reviewed byte-for-byte. This example only writes generated input and
                # output in its own fresh temporary tree to exercise CSV inference.
                self.assertEqual(
                    cases[key]["sha256"],
                    "8286041b8fd362b7dc1d6972dfbb72f43801806b07a5d7a7056b2998269bfa5c",
                )
                self.assertIn("std::env::temp_dir()", text)
                self.assertIn("fs::create_dir(&root).unwrap()", text)
                self.assertIn("fs::remove_dir_all(root).unwrap()", text)
                continue
            self.assertNotRegex(
                text,
                r"(?:\.csv|std::(?:fs|process))",
            )

    def test_manifest_rejects_untrusted_edits(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "cases"
            shutil.copytree(reproduce.EXAMPLES, root)
            meta = root / "manifest.json"
            original = meta.read_text()
            for edit in [
                lambda m: m.update(version=42),
                lambda m: m["projects"]["TR"].update(repository="other/code"),
                lambda m: m["projects"]["SK"].update(revision="HEAD"),
                lambda m: m["examples"].append(m["examples"][0]),
                lambda m: m["examples"][0].update(example="../escape"),
                lambda m: m["examples"][1].update(id="SK-0"),
                lambda m: m["examples"][1].update(kind="unconfirmed"),
                lambda m: m["examples"][1].update(expected=[]),
                lambda m: m["examples"][0].update(expected=["two\nlines"]),
            ]:
                data = json.loads(original)
                edit(data)
                meta.write_text(json.dumps(data))
                with self.assertRaises(ValueError):
                    reproduce.manifest(root)
            meta.write_text(original)
            extra = root / "unknown.rs"
            extra.write_text("fn main() {}")
            with self.assertRaisesRegex(ValueError, "differ"):
                reproduce.manifest(root)
            extra.unlink()
            path = next(root.glob("*.rs"))
            path.write_text(path.read_text() + "\n")
            with self.assertRaisesRegex(ValueError, "digest"):
                reproduce.manifest(root)

    def test_exact_output_including_whitespace(self):
        item = {"id": "SK-1", "expected": ["first", "second"]}
        reproduce.check_output(item, "first\r\nsecond\r\n")
        err = io.StringIO()
        with (
            contextlib.redirect_stderr(err),
            self.assertRaisesRegex(ValueError, "SK-1"),
        ):
            reproduce.check_output(item, "first\nsecond \n")
        self.assertIn("-second\n+second ", err.getvalue())

    def test_reject_bad_args_before_preparing_worktrees(self):
        with (
            patch.object(reproduce, "prepare") as build,
            contextlib.redirect_stderr(io.StringIO()),
        ):
            for args in (
                ["--offline", "SK-754"],
                ["--list", "TR-11"],
                ["--all", "--list"],
                ["SK-0"],
                ["--threads", "3"],
            ):
                with self.assertRaises(SystemExit) as error:
                    reproduce.main(args)
                self.assertEqual(error.exception.code, 2)
            build.assert_not_called()

    def test_deduplicate_requests_and_apply_build_settings(self):
        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(reproduce, "prepare", side_effect=lambda *args: args[2].mkdir()) as prepare,
            patch.object(reproduce, "run_case") as run_case,
            contextlib.redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(
                reproduce.main(
                    ["--offline", "--tr", tmp, "--threads", "2", "tr-11", "TR-11"]
                ),
                0,
            )
            self.assertEqual(prepare.call_count, 1)
            self.assertEqual(run_case.call_count, 1)
            item, root, env = run_case.call_args.args
            self.assertEqual(item["id"], "TR-11")
            self.assertEqual(env["CARGO_NET_OFFLINE"], "true")
            self.assertEqual(env["RAYON_NUM_THREADS"], "2")
            self.assertFalse(root.parent.exists())

    def test_all_selected_examples_exist_before_first_cargo_invocation(self):
        def run(item, folder, env):
            names = sorted(p.name for p in (folder / "examples").glob("*.rs"))
            self.assertEqual(names, ["group_coverage.rs", "rank_selection.rs"])
        with (
            patch.object(reproduce, "prepare", side_effect=lambda *args: args[2].mkdir()),
            patch.object(reproduce, "run_case", side_effect=run) as run_case,
            contextlib.redirect_stdout(io.StringIO()),
        ):
            self.assertEqual(reproduce.main(["TR-11", "TR-12"]), 0)
            self.assertEqual(run_case.call_count, 2)

    def test_stage_keeps_existing_examples(self):
        _, cases = reproduce.manifest()
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            examples = root / "examples"
            examples.mkdir()
            existing = examples / "rank_selection.rs"
            existing.write_text("upstream")
            with self.assertRaises(FileExistsError):
                reproduce.stage_case(cases["TR-11"], root)
            self.assertEqual(existing.read_text(), "upstream")

    def test_git_source_is_pinned_and_untouched(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source = root / "local repo"
            source.mkdir()
            git = ["git", "-C", str(source)]
            subprocess.run(git + ["init", "-q"], check=True)
            lock = source / "Cargo.lock"
            lock.write_text("# fixture\n")
            subprocess.run(git + ["add", lock.name], check=True)
            subprocess.run(
                git
                + [
                    "-c",
                    "user.name=Local Test",
                    "-c",
                    "user.email=fixture@example.invalid",
                    "-c",
                    "commit.gpgSign=false",
                    "commit",
                    "-qm",
                    "test",
                ],
                check=True,
            )
            rev = subprocess.check_output(
                git + ["rev-parse", "HEAD"], text=True
            ).strip()
            lock.write_text("# local unpublished edit\n")
            with contextlib.redirect_stdout(io.StringIO()):
                reproduce.prepare("TR", {"revision": rev}, root / "dest", source)
            self.assertEqual((root / "dest" / lock.name).read_text(), "# fixture\n")
            self.assertEqual(lock.read_text(), "# local unpublished edit\n")
            self.assertFalse((source / "examples").exists())
