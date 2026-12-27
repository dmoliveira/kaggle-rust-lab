"""Exercise staging, worker selection and failure handling without Cargo."""
import contextlib
import io
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import check_grouped as check


class GroupedStudy(unittest.TestCase):
    def test_independent_sources_and_worker_counts(self):
        observed = []

        def prepare(code, project, checkout, source):
            self.assertEqual(code, "TR")
            self.assertEqual(project["revision"], "7677442ac0fd55df2424152bd5b9e192569b882a")
            self.assertTrue(source.is_dir())
            checkout.mkdir()

        def capture(command, **opts):
            self.assertIn("--locked", command)
            self.assertIn("--release", command)
            self.assertIn("tr_20", command)
            self.assertTrue(opts["check"])
            self.assertEqual(opts["env"]["CARGO_NET_OFFLINE"], "true")
            folder = opts["cwd"]
            for name, relative in check.FILES.items():
                self.assertEqual((folder / relative).read_bytes(), (check.SOURCE / name).read_bytes())
            observed.append((folder, opts["env"]["RAYON_NUM_THREADS"]))

        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(check.reproduce, "prepare", side_effect=prepare),
            patch.object(check.subprocess, "run", side_effect=capture),
            patch("sys.argv", ["check_grouped.py", "--offline", "--tr", tmp]),
            contextlib.redirect_stdout(io.StringIO()),
        ):
            check.main()
        self.assertEqual([n for _, n in observed], ["1", "2"])
        self.assertTrue(all(not folder.exists() for folder, _ in observed))

    def test_reject_unsafe_staging(self):
        def redirect(code, project, checkout, source):
            checkout.mkdir()
            (checkout / "tests").symlink_to(source, target_is_directory=True)

        with (
            tempfile.TemporaryDirectory() as tmp,
            patch.object(check.reproduce, "prepare", side_effect=redirect),
            patch.object(check.subprocess, "run") as run,
            patch("sys.argv", ["check_grouped.py", "--offline", "--tr", tmp]),
        ):
            with self.assertRaisesRegex(ValueError, "symlink"):
                check.main()
            run.assert_not_called()
            self.assertEqual(list(Path(tmp).iterdir()), [])

    def test_missing_local_source(self):
        with (
            patch("sys.argv", ["check_grouped.py", "--offline"]),
            contextlib.redirect_stderr(io.StringIO()),
            self.assertRaises(SystemExit),
        ):
            check.main()
