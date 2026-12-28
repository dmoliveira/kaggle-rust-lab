#!/usr/bin/env python3
"""Recheck splitters, checkpoint selection and numerical examples on two pinned revisions."""

import argparse
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

if __package__:
    from .reproduce import EXAMPLES, prepare
else:
    from reproduce import EXAMPLES, prepare

PINS = {
    "TR": "381ca7832298a93414700a0492a06d7c23a561f9",
    "SK": "28ff92be63526f7f182c7535bd929f518be1cc14",
}
BINARIES = ("group_replay", "stop_replay", "module_replay", "device_replay", "resample_replay", "source_replay", "support_replay", "nested_replay")


def install(root, sources):
    """Use a new directory for all checkout, training and checkpoint writes."""
    base = root / "pinned"
    base.mkdir()
    for code, revision in PINS.items():
        prepare(code, {"revision": revision}, base / code.lower(), sources[code])
    package = root / "updates"
    for name in ("Cargo.toml", "Cargo.lock", *(f"src/bin/{x}.rs" for x in BINARIES)):
        source = EXAMPLES / "updates" / name
        if source.resolve() != source or not source.is_file():
            raise ValueError(f"Missing or unsafe source {name}")
        destination = package / name
        destination.parent.mkdir(exist_ok=True, parents=True)
        shutil.copyfile(source, destination)
    return package


def article_assignments():
    """Read the synthetic, class-aware fold assignments used by the interactive figure."""
    page = EXAMPLES.parent / "docs" / "assets" / "groups.js"
    fragment = page.read_text(encoding="utf-8").partition("const balancedAssignments = ")[2]
    table = json.loads(fragment.partition(";")[0])
    if set(table) != {"tr", "sk"} or any(len(values) != 64 for values in table.values()):
        raise ValueError("Expected two libraries with 64 seeds each")
    return [
        f"{key} {seed} {table[key][seed]}"
        for seed in range(64)
        for key in ("tr", "sk")
    ]


def compare_assignments(output):
    if output.splitlines() != article_assignments():
        raise ValueError("Published group assignments differ from the Rust replay")
    print("All 128 synthetic group assignments match the interactive figure.")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tr", type=Path, help="Local TabRivet Git repository, optional")
    parser.add_argument("--sk", type=Path, help="Local Scikit-learn in Rust Git repository, optional")
    parser.add_argument("--offline", action="store_true", help="Use cached crates and local repositories")
    choice = parser.add_mutually_exclusive_group()
    choice.add_argument("--modules-only", dest="example", action="store_const", const="module_replay",
                        help="Run only the numerical module examples")
    choice.add_argument("--example", choices=BINARIES, help="Run a single Rust example")
    args = parser.parse_args(argv)
    if args.offline and (args.tr is None or args.sk is None):
        parser.error("--offline requires both --tr and --sk")
    with tempfile.TemporaryDirectory(prefix="rust-lab-updates-") as temp:
        root = Path(temp)
        app = install(root, {"TR": args.tr, "SK": args.sk})
        env = dict(os.environ, RAYON_NUM_THREADS="2", CARGO_TARGET_DIR=str(root / "target"))
        build = ["cargo", "build", "--release", "--locked", "-j", "2"]
        build.extend(["--bin", args.example] if args.example else ["--bins"])
        if args.offline:
            build.append("--offline")
        subprocess.run(build, cwd=app, env=env, check=True)
        for name in ((args.example,) if args.example else BINARIES):
            exe = root / "target" / "release" / (name + (".exe" if os.name == "nt" else ""))
            extra = [root / "synthetic"] if name == "stop_replay" else []
            subprocess.run([exe, *extra], cwd=app, env=env, check=True)
        if args.example and args.example != "group_replay":
            return
        groups = root / "target" / "release" / ("group_replay.exe" if os.name == "nt" else "group_replay")
        exported = subprocess.run(
            [groups, "--assignments"], cwd=app, env=env, check=True, stdout=subprocess.PIPE, text=True
        )
        compare_assignments(exported.stdout)


if __name__ == "__main__":
    main()
