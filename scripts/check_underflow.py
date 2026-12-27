#!/usr/bin/env python3
"""Compare a research patch for SK-756 with the revision from the original report."""

import argparse
import hashlib
import json
import math
import os
import platform
import re
import shutil
import statistics
import subprocess
import tempfile
from pathlib import Path

if __package__:
    from . import reproduce
else:
    import reproduce

FIXTURE = reproduce.EXAMPLES / "checks" / "sk_756.rs"
EXPERIMENT = reproduce.EXAMPLES / "sk-756"
TARGET = "src/metrics/regression_stats.rs"
ORIGINAL = "63f940d2b3c7710e9e1ae24bd1204e6dd0f7c40d62bb8fe0163c72cd159a5eca"
CANDIDATE = "0837621b0071867a6a3b98e12f8ad2886947f2c4e287a7201fd62623a9f5c0ab"
SETTINGS = ["--locked", "--release", "--features", "serde"]
CASES = ("standard", "perfect", "bias", "tiny")
ROUNDS = 4


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_probe(text, variant, run):
    entries = []
    expected = {
        "standard": 1.5715892074,
        "perfect": 0.0,
        "bias": 0.5,
        "tiny": 0.0 if variant == "original" else 1.5715892074,
    }
    for line in text.splitlines():
        case, trial, nanos, ratio = line.split(",")
        nanos = float(nanos)
        ratio = float(ratio)
        if not math.isfinite(nanos) or nanos <= 0 or ratio != expected[case]:
            raise ValueError(f"Unexpected measurement for {variant} {case}")
        entries.append(
            {
                "round": run,
                "case": case,
                "variant": variant,
                "block": int(trial) - 1,
                "nsPerRow": nanos,
                "normalizedRmse": ratio,
            }
        )
    if [(x["case"], x["block"]) for x in entries] != [
        (s, i) for s in CASES for i in range(1, 21)
    ]:
        raise ValueError("Unmatched probe blocks")
    return entries


def build(cwd, env, variant):
    # Give both builds separate Cargo target roots, even with a persistent cache.
    build_dir = Path(env["CARGO_TARGET_DIR"]) / ("sk-756-" + variant)
    env = {**env, "CARGO_TARGET_DIR": str(build_dir)}
    is_original = variant == "original"
    wanted = ORIGINAL if is_original else CANDIDATE
    if digest(cwd / TARGET) != wanted:
        raise ValueError("Unexpected library source")
    print("Checking", variant, flush=True)

    def cargo(command, options, check=True):
        return subprocess.run(
            ["cargo", command, *SETTINGS, *options],
            cwd=cwd,
            env=env,
            check=check,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )

    try:
        cases = cargo("test", ["--test", "sk_756", "--", "--test-threads=1"], False)
        outcomes = dict(
            re.findall(r"^test (\w+) \.\.\. (ok|FAILED)$", cases.stdout, re.M)
        )
        matches = all(
            (result == "ok") == ((not is_original) or name.startswith("control_"))
            for name, result in outcomes.items()
        )
        if len(outcomes) != 11 or not matches or (cases.returncode == 0) == is_original:
            raise ValueError(cases.stdout)
        primary = cargo(
            "test",
            [
                "--lib",
                "--test",
                "checkpoints",
                "--test",
                "regression_metrics",
                "--",
                "--test-threads=2",
            ],
        )
        scores = re.findall(
            r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored", primary.stdout
        )
        if len(scores) != 3 or sum(int(v) for v, _ in scores) < 20:
            raise ValueError(primary.stdout)
        cargo("build", ["--example", "energy_probe"])
    except subprocess.CalledProcessError as exc:
        print(exc.stdout)
        raise
    dest = cwd.parent / variant
    binary = Path(env["CARGO_TARGET_DIR"]) / "release/examples/energy_probe"
    shutil.copy2(binary, dest)
    results = {
        "source": wanted,
        "checks": outcomes,
        "upstreamPassed": sum(int(x) for x, _ in scores),
        "upstreamIgnored": sum(int(x) for _, x in scores),
    }
    print(
        variant,
        "acceptance",
        list(outcomes.values()).count("ok"),
        "/ 11, upstream",
        results["upstreamPassed"],
        "passed,",
        results["upstreamIgnored"],
        "ignored",
        flush=True,
    )
    return results


def summarize(rows):
    output = []
    for key in CASES:
        for variant in ["original", "candidate"]:
            group = [v for v in rows if v["case"] == key and v["variant"] == variant]
            vals = sorted(v["nsPerRow"] for v in group)
            if len(vals) != ROUNDS * 20:
                raise ValueError("Incomplete measurements")
            output.append(
                {
                    "case": key,
                    "variant": variant,
                    "blocks": len(vals),
                    "medianNs": statistics.median(vals),
                    "p95Ns": vals[math.ceil(0.95 * len(vals)) - 1],
                    "p99Ns": vals[math.ceil(0.99 * len(vals)) - 1],
                    "normalizedRmse": group[0]["normalizedRmse"],
                }
            )
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--sk", type=Path, help="Local Git checkout containing the original commit"
    )
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--target-dir", type=Path)
    parser.add_argument(
        "--output", type=Path, help="Write a new JSON file with every measurement"
    )
    args = parser.parse_args()
    if args.offline and args.sk is None:
        parser.error("--offline requires a local --sk path")
    if args.output and args.output.exists():
        parser.error("Choose a new output path")
    project = reproduce.manifest()[0]["SK"]
    with tempfile.TemporaryDirectory(prefix="regression-check-") as folder:
        root = Path(folder)
        cwd = root / "library"
        target = args.target_dir.resolve() if args.target_dir else root / "target"
        env = {
            **os.environ,
            "CARGO_TERM_COLOR": "never",
            "RAYON_NUM_THREADS": "1",
            "CARGO_TARGET_DIR": str(target),
            "CARGO_BUILD_JOBS": os.environ.get("CARGO_BUILD_JOBS", "2"),
        }
        if args.offline:
            env["CARGO_NET_OFFLINE"] = "true"
        reproduce.prepare("SK", project, cwd, args.sk)
        for path, rel in [
            (FIXTURE, "tests/sk_756.rs"),
            (EXPERIMENT / "probe.rs", "examples/energy_probe.rs"),
        ]:
            dest = cwd / rel
            if not dest.resolve().is_relative_to(cwd.resolve()):
                raise ValueError("Unexpected target path")
            dest.parent.mkdir(exist_ok=True)
            with dest.open("xb") as file:
                file.write(path.read_bytes())
        patch = EXPERIMENT / "underflow.patch"
        git = ["git", "-C", str(cwd)]
        subprocess.run(git + ["apply", "--check", str(patch)], check=True)
        report = {
            "revision": project["revision"],
            "patchSha256": digest(patch),
            "probeSha256": digest(EXPERIMENT / "probe.rs"),
            "testSha256": digest(FIXTURE),
            "machine": platform.machine(),
            "platform": platform.system(),
            "rustc": subprocess.check_output(["rustc", "-Vv"], text=True).strip(),
            "rayonThreads": 1,
            "rows": 150000,
            "warmBlocks": 2,
            "iterationsPerBlock": 5,
            "rounds": ROUNDS,
            "original": build(cwd, env, "original"),
        }
        subprocess.run(git + ["apply", str(patch)], check=True)
        if (
            subprocess.check_output(git + ["diff", "--name-only"], text=True).strip()
            != TARGET
        ):
            raise ValueError("Unexpected patch contents")
        report["candidate"] = build(cwd, env, "candidate")
        if digest(root / "candidate") == digest(root / "original"):
            raise ValueError("The two builds returned identical benchmark binaries")
        rows = []
        for i in range(ROUNDS):
            pair = ("original", "candidate")
            for variant in pair if i % 2 == 0 else pair[::-1]:
                raw = subprocess.check_output(
                    [root / variant], cwd=cwd, env=env, text=True
                )
                rows.extend(read_probe(raw, variant, i + 1))
        report["measurements"] = rows
        report["summary"] = summarize(rows)
        for result in report["summary"]:
            print(result)
        if args.output:
            with args.output.open("x", encoding="utf-8") as out:
                json.dump(report, out, allow_nan=False, indent=2)
                out.write("\n")


if __name__ == "__main__":
    main()
