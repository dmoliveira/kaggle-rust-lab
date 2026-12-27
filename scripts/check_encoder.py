#!/usr/bin/env python3
"""Reproduce the target encoder failure and check a separate candidate build."""
import argparse
import hashlib
import json
import platform
import statistics
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

if __package__:
    from . import reproduce
else:
    import reproduce

SRC = Path("src/preprocessing/target.rs")
FIXTURE = reproduce.EXAMPLES / "checks" / "sk_761.rs"
PATCH = reproduce.EXAMPLES / "sk-761" / "encoder.patch"
PINNED = "19b16026027724f58f203e6eb070a2d1bf71be268444fb30ce364d8cff724a7c"
CHANGED = "ae3aeb72b1a38971f8026d0568a0a3d85c7d0b3318a6be6eb74e6624ab0c8d04"
CASES = {
    "issue_nan", "silent_prior", "sweep_scales", "variance_weighted_nonconstant",
    "complete_refits_across_multiple_features", "missing_level",
    "changing_holdout_does_not_change_its_encoding", "binary_labels_unchanged",
    "constant_prior_and_unseen", "explicit_zero",
}
EXPECTED_FAILURES = CASES - {"binary_labels_unchanged", "constant_prior_and_unseen", "explicit_zero"}


def verify_cases(lines, code, candidate):
    """Require the exact failing set. A compiler or linker failure cannot count."""
    records = {}
    for line in lines.splitlines():
        fields = line.split()
        if len(fields) == 4 and fields[0] == "test" and fields[2] == "...":
            _, name, _, outcome = fields
            if name in records or outcome not in ("ok", "FAILED"):
                raise ValueError(f"Unexpected test result {line}")
            records[name] = outcome
    failed = {k for k in records if records[k] == "FAILED"}
    expected = set() if candidate else EXPECTED_FAILURES
    if set(records) != CASES or failed != expected or code != (0 if candidate else 101):
        raise ValueError(f"Unexpected encoder results, return code {code}, cases {records}")
    return sorted(failed)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def apply_candidate(src):
    if digest(src / SRC) != PINNED:
        raise ValueError("Unexpected original encoder")
    subprocess.run(["git", "apply", "--check", str(PATCH)], cwd=src, check=True)
    subprocess.run(["git", "apply", str(PATCH)], cwd=src, check=True)
    names = subprocess.check_output(["git", "diff", "--name-only"], cwd=src, text=True)
    if names.splitlines() != [str(SRC)] or digest(src / SRC) != CHANGED:
        raise ValueError("Unexpected candidate changes")


def collect(programs, destination):
    """Alternate the order of two separately built executables."""
    observations = []
    for run in range(4):
        for name in (list(programs)[::-1] if run % 2 else list(programs)):
            exe = programs[name]
            rows = subprocess.check_output([exe], text=True, env=dict(
                os.environ, RAYON_NUM_THREADS="1")).splitlines()
            expected = [(case, trial) for case in ("binary", "ordinary", "tiny")
                        for trial in range(1, 17)]
            if len(rows) != len(expected):
                raise ValueError("Missing timing rows")
            for row, (case, trial) in zip(rows, expected):
                kind, number, nanos, errors = row.split(",")
                expected_errors = 16384 if name == "original" and kind == "tiny" else 0
                if ((kind, int(number)) != (case, trial) or int(errors) != expected_errors
                        or int(nanos) <= 0):
                    raise ValueError(f"Unexpected probe result {row}")
                observations.append(dict(
                    variant=name, round=run, case=case, trial=trial,
                    nanos=int(nanos), mismatches=int(errors)))
    for case in ("binary", "ordinary", "tiny"):
        for name in programs:
            values = sorted(o["nanos"] / 8192 for o in observations
                            if o["case"] == case and o["variant"] == name)
            print(case, name, "ns/row median and p95", round(statistics.median(values), 2),
                  round(values[60], 2), flush=True)
    record = dict(
        platform=platform.system() + " " + platform.machine(),
        rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
        revision=reproduce.manifest()[0]["SK"]["revision"],
        rows=8192, features=3, repeats=4, trials=16,
        sha256={"source": PINNED, "patched": CHANGED, "tests": digest(FIXTURE),
                "patch": digest(PATCH), "probe": digest(PATCH.parent / "probe.rs")},
        observations=observations)
    with destination.open("x", encoding="utf-8") as f:
        json.dump(record, f, indent=2)
        f.write("\n")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--sk", type=Path, help="Local source for the pinned revision")
    p.add_argument("--offline", action="store_true")
    p.add_argument("--target-dir", type=Path, help="Optional persistent build cache")
    p.add_argument("--measure", type=Path, help="Write measurements to a new JSON file")
    args = p.parse_args()
    if args.measure and args.measure.exists():
        p.error("Choose a new output path for measurements")
    programs = {}
    if args.offline and args.sk is None:
        p.error("An offline run requires --sk")
    project = reproduce.manifest()[0]["SK"]
    with tempfile.TemporaryDirectory(prefix="encoder-761-") as tmp:
        root = Path(tmp)
        cache = args.target_dir.resolve() if args.target_dir else root / "build"
        for variant in ("original", "candidate"):
            work = root / variant
            reproduce.prepare("SK", project, work, args.sk)
            env = dict(os.environ, CARGO_TARGET_DIR=str(cache / ("sk761-" + variant)),
                       CARGO_BUILD_JOBS="2", RAYON_NUM_THREADS="1")
            if args.offline:
                env["CARGO_NET_OFFLINE"] = "true"
            if digest(work / SRC) != PINNED:
                raise ValueError("Incorrect source revision")
            if variant == "candidate":
                apply_candidate(work)
            test = work / "tests" / "sk_761.rs"
            if test.exists():
                raise FileExistsError(test)
            shutil.copyfile(FIXTURE, test)
            cargo = ["cargo", "test", "--locked", "--release"]
            subprocess.run(
                cargo + ["--lib", "--test", "preprocess", "--test", "target_encoding", "-q"],
                cwd=work, env=env, check=True,
            )
            out = subprocess.run(
                cargo + ["--test", "sk_761", "--", "--format", "pretty", "--color", "never"],
                cwd=work, env=env, text=True, stdout=subprocess.PIPE,
            )
            print(out.stdout, end="")
            failed = verify_cases(out.stdout, out.returncode, variant == "candidate")
            print(f"Verified {variant} with {len(CASES) - len(failed)}/{len(CASES)} checks passing", flush=True)
            if args.measure:
                dest = work / "examples" / "sk761_probe.rs"
                if dest.exists():
                    raise FileExistsError(dest)
                shutil.copyfile(PATCH.parent / "probe.rs", dest)
                subprocess.run(
                    ["cargo", "build", "--locked", "--release", "--example", "sk761_probe"],
                    cwd=work, env=env, check=True)
                programs[variant] = Path(env["CARGO_TARGET_DIR"]) / "release/examples/sk761_probe"
        if args.measure:
            collect(programs, args.measure)


if __name__ == "__main__":
    main()
