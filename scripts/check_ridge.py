#!/usr/bin/env python3
"""Test the Ridge origin correction on two clean builds of the pinned Rust library."""
import argparse
import hashlib
import json
import math
import os
import platform
import statistics
import subprocess
import tempfile
from pathlib import Path

if __package__:
    from . import reproduce
else:
    import reproduce

SRC = Path("src/linear_model.rs")
FIXTURE = reproduce.EXAMPLES / "checks/sk_762.rs"
PATCH = reproduce.EXAMPLES / "sk-762/ridge.patch"
PROBE = PATCH.with_name("probe.rs")
PINNED = "a1cbc1e49b6357115b8d7b51517130e19888031b2ce932a37f0c87431ab1b8b8"
CHANGED = "035447d3734ac3ab34ea540c1a24bc368368be52f2aa0f2402fcf3bdc96ee9c9"
FAILURES = {
    "reported_example", "reversed_with_constant_column", "shifted_feature_and_target",
    "response_only_partial_fit", "mean_needed_after_two_singletons",
    "all_row_orders_and_boundaries", "parallel_and_short_last_shard",
    "intercept_when_representable", "resume_after_json", "invalid_json_correction",
}
CONTROLS = {"ordinary_and_exact_midpoint", "already_rounded_input", "unchanged_after_bad_shape", "old_json"}
SERDE = {"resume_after_json", "invalid_json_correction", "old_json"}
SUITES = ("ridge", "stream", "generated_invariants", "proof_contracts", "checkpoints",
          "linear_state", "input_fuzz")
SHAPES = ("narrow", "ordinary", "translated")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(lines, status, patched, serde):
    selected = FAILURES | CONTROLS
    if not serde:
        selected = selected - SERDE
    expected = set() if patched else FAILURES & selected
    results = {}
    for line in lines.splitlines():
        parts = line.split()
        if len(parts) == 4 and parts[0] == "test" and parts[2] == "...":
            _, key, _, value = parts
            if value not in ("ok", "FAILED") or key in results:
                raise ValueError(f"Invalid result {line}")
            results[key] = value
    if set(results) != selected or status != (101 if expected else 0):
        raise ValueError(f"Incomplete Ridge checks, exit {status}, cases {results}")
    if {key for key, outcome in results.items() if outcome == "FAILED"} != expected:
        raise ValueError(f"Unexpected set of failures {results}")
    return len(selected) - len(expected), len(selected)


def measure(programs, revision, output):
    data = []
    for run in range(4):
        order = list(programs)
        if run % 2:
            order.reverse()
        for name in order:
            rows = subprocess.check_output(
                [programs[name]], text=True, env=dict(os.environ, RAYON_NUM_THREADS="1")
            ).splitlines()
            for line, (shape, trial) in zip(
                rows, ((s, i) for s in SHAPES for i in range(1, 17)), strict=True
            ):
                case, index, nanos, slope = line.split(",")
                expected = 1/3 if case == "translated" and name == "original" else 0.5
                if ((case, int(index)) != (shape, trial) or int(nanos) <= 0 or
                        not math.isclose(float(slope), expected, rel_tol=0, abs_tol=1e-12)):
                    raise ValueError(f"Unexpected timing output {line}")
                data.append(dict(variant=name, round=run, case=case, trial=trial,
                                 nanos=int(nanos), slope=float(slope)))
    for case in SHAPES:
        for variant in programs:
            times = sorted(r["nanos"]/16384 for r in data
                           if r["case"] == case and r["variant"] == variant)
            print(case, variant, "median and p95 ns/row",
                  round(statistics.median(times), 2), round(times[60], 2))
    record = dict(platform=platform.system() + " " + platform.machine(),
                  rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
                  revision=revision, rows=16384, repeats=4, trials=16, rayon_threads=1,
                  features={"narrow": 1, "ordinary": 16, "translated": 16},
                  sha256=dict(source=PINNED, patched=CHANGED, patch=digest(PATCH),
                              tests=digest(FIXTURE), probe=digest(PROBE)), observations=data)
    with output.open("x", encoding="utf-8") as f:
        json.dump(record, f, indent=2)
        f.write("\n")


def build(work, cache, args, candidate):
    variant = "candidate" if candidate else "original"
    if digest(work / SRC) != PINNED:
        raise ValueError("Unexpected source before patch")
    if candidate:
        for flags in [["--check"], []]:
            subprocess.run(["git", "apply", *flags, str(PATCH)], check=True, cwd=work)
        files = subprocess.check_output(["git", "diff", "--name-only"], text=True, cwd=work)
        if files.splitlines() != [str(SRC)] or digest(work / SRC) != CHANGED:
            raise ValueError("Unexpected path or contents after patch")
    env = dict(os.environ, CARGO_TARGET_DIR=str(cache), CARGO_BUILD_JOBS="2",
               RAYON_NUM_THREADS="2", RUST_TEST_THREADS="1")
    if args.offline:
        env["CARGO_NET_OFFLINE"] = "true"
    for source, path in [(FIXTURE, "tests/sk_762.rs"), (PROBE, "examples/sk762_probe.rs")]:
        with (work / path).open("xb") as target:
            target.write(source.read_bytes())
    test = ["cargo", "test", "--locked", "--release"]
    suites = [arg for name in SUITES for arg in ("--test", name)]
    subprocess.run(test + ["--features", "serde", "--lib", *suites, "--quiet"],
                   env=env, cwd=work, check=True)
    for serde in (True, False):
        features = ["--features", "serde"] if serde else []
        command = test + features + ["--test", "sk_762", "--", "--format", "pretty", "--color", "never"]
        ran = subprocess.run(command, env=env, cwd=work, text=True, stdout=subprocess.PIPE)
        print(ran.stdout, end="")
        passed, total = verify(ran.stdout, ran.returncode, candidate, serde)
        print(f"{variant}, serde={serde}: {passed}/{total} passed as expected", flush=True)
    if args.measure:
        subprocess.run(["cargo", "build", "--locked", "--release", "--example", "sk762_probe"],
                       cwd=work, env=env, check=True)
        return cache / "release/examples" / ("sk762_probe.exe" if os.name == "nt" else "sk762_probe")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--sk", type=Path, help="Local Git source for the pinned commit")
    p.add_argument("--offline", action="store_true")
    p.add_argument("--target-dir", type=Path, help="Parent for two independent Cargo caches")
    p.add_argument("--measure", type=Path, help="Write timings and slopes to a new file")
    args = p.parse_args()
    if args.offline and not args.sk:
        p.error("An offline run requires --sk")
    if args.measure and args.measure.exists():
        p.error("The measurements file must be new")
    project = reproduce.manifest()[0]["SK"]
    with tempfile.TemporaryDirectory(prefix="ridge-762-") as tmp:
        root = Path(tmp)
        cache = args.target_dir.resolve() if args.target_dir else root / "build"
        programs = {}
        for variant in ("original", "candidate"):
            work = root / variant
            reproduce.prepare("SK", project, work, args.sk)
            programs[variant] = build(work, cache / ("sk762-" + variant), args, variant == "candidate")
        if args.measure:
            measure(programs, project["revision"], args.measure)


if __name__ == "__main__":
    main()
