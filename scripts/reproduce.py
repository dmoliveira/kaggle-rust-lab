#!/usr/bin/env python3
"""Run independent, synthetic examples from the lab's Rust issue reports."""

import argparse
import difflib
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

EXAMPLES = Path(__file__).resolve().parents[1] / "reproductions"
REPOS = {
    "TR": "dmoliveira/tabrivet-rust-tabular-deep-learning",
    "SK": "dmoliveira/scikit-learn-in-rust",
}


def manifest(directory=EXAMPLES):
    """Validate all names, source digests and output references before building."""
    meta = json.loads((directory / "manifest.json").read_text(encoding="utf-8"))
    projects = meta["projects"]
    if meta["version"] != 1 or set(projects) != set(REPOS):
        raise ValueError("Unknown index format or project")
    for code, source in projects.items():
        if source["repository"] != REPOS[code] or not re.fullmatch(
            r"[a-f0-9]{40}", source["revision"]
        ):
            raise ValueError("Expected a pinned repository revision")
    rows = {}
    names = set()
    for item in meta["examples"]:
        key = item["id"]
        name = item["example"]
        code = key.split("-")[0]
        if code not in REPOS or not re.fullmatch(r"[A-Z]+-[1-9][0-9]*", key):
            raise ValueError(f"Invalid issue number {key}")
        if key in rows or name in names or not re.fullmatch(r"[a-z][a-z0-9_]*", name):
            raise ValueError(f"Invalid or repeated example {key}")
        if item["kind"] not in (
            "enhancement",
            "correctness",
            "performance",
            "documentation",
        ):
            raise ValueError(f"Unknown report type for {key}")
        if (
            not item["summary"].strip()
            or not isinstance(item["expected"], list)
            or not item["expected"]
        ):
            raise ValueError(f"Missing reference for {key}")
        if any(not isinstance(s, str) or "\n" in s for s in item["expected"]):
            raise ValueError(f"Invalid output for {key}")
        path = directory / f"{name}.rs"
        if (
            path.is_symlink()
            or hashlib.sha256(path.read_bytes()).hexdigest() != item["sha256"]
        ):
            raise ValueError(f"Source digest mismatch for {key}")
        names.add(name)
        rows[key] = item
    if not rows or names != {path.stem for path in directory.glob("*.rs")}:
        raise ValueError("The source files and manifest differ")
    return projects, rows


def prepare(code, project, destination, source=None):
    """Check out the exact commit into a new directory. Never edit a caller's checkout."""
    rev = project["revision"]
    remote = (
        f"https://github.com/{REPOS[code]}.git"
        if source is None
        else source.resolve().as_uri()
    )
    destination.mkdir()
    git = ["git", "-C", str(destination)]
    subprocess.run(git + ["init", "-q"], check=True)
    subprocess.run(
        git + ["fetch", "-q", "--no-tags", "--depth=1", remote, rev], check=True
    )
    subprocess.run(git + ["checkout", "-q", "--detach", "FETCH_HEAD"], check=True)
    head = subprocess.check_output(git + ["rev-parse", "HEAD"], text=True).strip()
    if head != rev or not (destination / "Cargo.lock").is_file():
        raise ValueError(f"Expected {code} at {rev} with its committed Cargo.lock")
    print(f"Checked {code} at {head}", flush=True)


def check_output(item, actual):
    wanted = item["expected"]
    received = actual.splitlines()
    if wanted != received:
        print(
            "\n".join(
                difflib.unified_diff(
                    wanted,
                    received,
                    fromfile="reported",
                    tofile="observed",
                    lineterm="",
                )
            ),
            file=sys.stderr,
        )
        raise ValueError(f"Output differs for {item['id']}")


def stage_case(item, folder):
    """Install all selected examples before Cargo reads the source tree."""
    name = item["example"]
    example = folder / "examples" / f"{name}.rs"
    if example.parent.is_symlink():
        raise ValueError("Unexpected examples directory")
    example.parent.mkdir(exist_ok=True)
    with example.open("xb") as out:
        out.write((EXAMPLES / example.name).read_bytes())


def run_case(item, folder, env):
    name = item["example"]
    result = subprocess.run(
        ["cargo", "run", "--quiet", "--release", "--locked", "--example", name],
        cwd=folder,
        env=env,
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    )
    print(result.stdout, end="")
    check_output(item, result.stdout)
    print(f"Matched {item['id']} ({item['kind']})", flush=True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "cases", metavar="ISSUE", nargs="*", help="Issue keys such as TR-11 SK-754"
    )
    parser.add_argument(
        "--list", action="store_true", help="List cases and exit without building"
    )
    parser.add_argument("--all", action="store_true", help="Run all available cases")
    parser.add_argument("--tr", type=Path, help="Local TabRivet Git repository")
    parser.add_argument(
        "--sk", type=Path, help="Local Scikit-learn in Rust Git repository"
    )
    parser.add_argument(
        "--offline", action="store_true", help="Use local Git and Cargo caches only"
    )
    parser.add_argument(
        "--threads", type=int, choices=[1, 2], default=1, help="Rayon runtime threads"
    )
    parser.add_argument(
        "--target-dir", type=Path, help="Optional reusable Cargo build directory"
    )
    args = parser.parse_args(argv)
    projects, cases = manifest()
    if sum((bool(args.cases), args.all, args.list)) > 1:
        parser.error("Choose issue keys, --all or --list")
    if args.list or not (args.cases or args.all):
        for key, item in cases.items():
            code, number = key.split("-")
            print(
                f"{key:8} {item['summary']}  https://github.com/{REPOS[code]}/issues/{number}"
            )
        return 0
    selected = (
        list(cases) if args.all else list(dict.fromkeys(s.upper() for s in args.cases))
    )
    unknown = set(selected).difference(cases)
    if unknown:
        parser.error("Unknown keys " + ", ".join(sorted(unknown)))
    sources = {"TR": args.tr, "SK": args.sk}
    required = list(dict.fromkeys(key.split("-")[0] for key in selected))
    for code in required:
        source = sources[code]
        if args.offline and source is None:
            parser.error(f"--offline requires --{code.lower()} for this selection")
        if source is not None and not source.is_dir():
            parser.error(f"Cannot find the local {code} repository")
    with tempfile.TemporaryDirectory(prefix="kaggle-rust-repro-") as tmp:
        root = Path(tmp)
        target = args.target_dir.resolve() if args.target_dir else root / "target"
        env = dict(
            os.environ,
            TMPDIR=str(root),
            TMP=str(root),
            TEMP=str(root),
            RAYON_NUM_THREADS=str(args.threads),
            CARGO_TARGET_DIR=str(target),
            CARGO_BUILD_JOBS=os.getenv("CARGO_BUILD_JOBS", "2"),
        )
        if args.offline:
            env["CARGO_NET_OFFLINE"] = "true"
        for code in required:
            prepare(code, projects[code], root / code, sources[code])
        # A build script may watch the package directory. Adding examples
        # between Cargo invocations can then rebuild the entire library.
        for key in selected:
            stage_case(cases[key], root / key.split("-")[0])
        for key in selected:
            run_case(cases[key], root / key.split("-")[0], env)
    print(f"{len(selected)} reported outputs reproduced.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as exc:
        print(f"Reproduction failed. {exc}", file=sys.stderr)
        sys.exit(1)
