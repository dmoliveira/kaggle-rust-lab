#!/usr/bin/env python3
"""Check weighted visit counts and two sparse optimizers using invented data."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

if __package__:
    from .reproduce import EXAMPLES, prepare
else:
    from reproduce import EXAMPLES, prepare


REVISION = "0a96b3c1dbe9ee8dd092af7a4c11a5cc892ce963"
FILES = ("Cargo.toml", "Cargo.lock", "src/bin/paired.rs")


def install(root, source):
    """Put a clean dependency and only the example sources in a temporary tree."""
    parent = root / "pinned"
    parent.mkdir()
    prepare("SK", {"revision": REVISION}, parent / "sk", source)
    package = root / "paired"
    for name in FILES:
        src = EXAMPLES / "paired" / name
        if src.resolve() != src or not src.is_file():
            raise ValueError(f"Missing or unsafe example {name}")
        dest = package / name
        dest.parent.mkdir(exist_ok=True, parents=True)
        shutil.copyfile(src, dest)
    return package


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sk", type=Path, help="Read the exact commit from a local Git repository.")
    parser.add_argument("--offline", action="store_true", help="Use only local sources and the Cargo cache.")
    args = parser.parse_args(argv)
    if args.offline and args.sk is None:
        parser.error("--offline requires --sk")
    with tempfile.TemporaryDirectory(prefix="rust-lab-paired-") as directory:
        root = Path(directory)
        package = install(root, args.sk)
        env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), RAYON_NUM_THREADS="1")
        command = ["cargo", "run", "--release", "--locked", "--bin", "paired", "-j", "1"]
        if args.offline:
            command.append("--offline")
        subprocess.run(command, cwd=package, env=env, check=True)


if __name__ == "__main__":
    main()
