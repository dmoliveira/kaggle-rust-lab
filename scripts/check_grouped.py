#!/usr/bin/env python3
"""Run the grouped regression prototype against the unchanged TabRivet revision."""
import argparse
import os
import subprocess
import tempfile
from pathlib import Path

if __package__:
    from . import reproduce
else:
    import reproduce

FILES = {"grouped.rs": "tests/tr_20/grouped.rs", "suite.rs": "tests/tr_20.rs"}
SOURCE = reproduce.EXAMPLES / "tr-20"


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--tr", type=Path, help="Local Git source for the pinned commit")
    p.add_argument("--offline", action="store_true")
    p.add_argument("--target-dir", type=Path, help="Optional Cargo build directory")
    args = p.parse_args()
    if args.offline and not args.tr:
        p.error("An offline run requires --tr")
    project = reproduce.manifest()[0]["TR"]
    with tempfile.TemporaryDirectory(prefix="grouped-20-") as tmp:
        root = Path(tmp).resolve()
        folder = root / "tr"
        reproduce.prepare("TR", project, folder, args.tr)
        for name, target in FILES.items():
            path = folder / target
            if path.resolve() != path:
                raise ValueError("Unexpected symlink in tests directory")
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open("xb") as out:
                out.write((SOURCE / name).read_bytes())
        cache = args.target_dir.resolve() if args.target_dir else root / "build"
        env = dict(os.environ, CARGO_TARGET_DIR=str(cache), CARGO_BUILD_JOBS="2")
        if args.offline:
            env["CARGO_NET_OFFLINE"] = "true"
        for workers in ("1", "2"):
            print(f"Rayon workers: {workers}", flush=True)
            subprocess.run(["cargo", "test", "--locked", "--release", "--test", "tr_20",
                            "--", "--test-threads=1"], check=True, cwd=folder,
                           env=dict(env, RAYON_NUM_THREADS=workers))


if __name__ == "__main__":
    main()
