#!/usr/bin/env python3
"""Check the Rust library additions on exact historical revisions using synthetic inputs."""

import argparse
import hashlib
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

if __package__:
    from .reproduce import EXAMPLES, prepare
else:
    from reproduce import EXAMPLES, prepare

# Keep these separate from the original reference calculations in verify_updates.
REVISIONS = {
    "sk773": "f9209328e3dd5621131b817815b1135cb3612fad",
    "tr27": "6c6de875c16e8cfdf56bb30039af7b55da38d921",
    "tr28": "6db1260d2b2f5e3aa31bb239bfdfb8d4d7624864",
}
MERGED = {
    "trMerged": "a013e3b6a8b7d5686d62f41fae5e97243508ec66",
    "skMerged": "1afc513e85b79f4cda84ee9ea0e100cfc18e3d93",
}
NESTING = {
    "tr33": "589dc15be8312909f39e3f751826f246d4492400",
    "sk775": "85c6de7da7fe2351bf449a6364030f04fe6334f9",
}
PAIRED = {
    "tr36": "f3b935cced54ee7ef3310489aa2f2976b2930cec",
    "sk779": "8162334f46245269e4bcce182212d7e5704d5306",
}
BUDGETS = {
    "tr49": "83467c786a2490e30fd6f35fe66de83fc1ca0352",
    "sk793": "b7e77cb6bc7521194b57f31aff57b34146f6be3a",
}
RECALL = {
    "tr49": BUDGETS["tr49"],
    "sk800": "5ee942610a0194beb6f8c787bd9d138dc6e55f16",
}
RANKING = {
    "sk806": "e487a161e19f1ad7510a329afaddd45c4158ed5f",
    "tr51": "31a717331ee76dbdb3d812767bf351502189be83",
}
REFERENCES = {
    "sk815": "d53bd4b57515b59554ae7fab11278ab3c03234e6",
    "tr51": RANKING["tr51"],
}
RECHECKS = {
    "sk817": "a38fc3fe46a795a3cdc19e6d929d7fd63705ad15",
    "tr63": "8339e1b1cc2851dc8ef5c4cfd872090823f6a994",
}
TRANSFERS = {
    "sk820": "69df6b933e9d2795e23534020bdc3aaa92b671da",
    "tr64": "25d1f26b4fbf2992b3c5989d321439f093294472",
}
STANDALONE = {
    "transfers": (TRANSFERS, "sk820", "tr64"),
    "references": (REFERENCES, "sk815", "tr51"),
    "rechecks": (RECHECKS, "sk817", "tr63"),
}
RANKING_EXAMPLES = ("follow_up", "fixed_precision", "crossed")
RECENT_EXAMPLES = ("budgets", "balanced", "precision_draws", "fixed_recall")
PAIRED_EXAMPLES = ("paired", "auc_draws", "vocabulary")
EXPERIMENTS = {
    "scikit": "tr27",
    "tabrivet": "tr27",
    "coverage": "tr28",
}


def paired_lock(original):
    """Keep earlier builds pinned. The paired revision promotes one transitive dependency."""
    table = b'name = "scikit-learn-in-rust"\n'
    start = b' "ndarray 0.17.2",\n'
    before, marker, rest = original.partition(table)
    section, end, tail = rest.partition(b"\n[[package]]")
    if not marker or not end or section.count(start) != 1:
        raise ValueError("Missing dependency table for the paired example")
    lock = before + marker + section.replace(start, start + b' "num-bigint",\n') + end + tail
    if hashlib.sha256(lock).hexdigest() != "4d0ef7fe3cf3eedbe804d2fd48884d5ee3ba33912136266cdd236c074347809c":
        raise ValueError("Unexpected paired lockfile. Recheck the exact dependencies with Cargo")
    return lock


def assemble(root, programs, sources, *, merged=False):
    """Materialize just the requested programs and the revisions their manifests require."""
    if not programs:
        raise ValueError("Select a named experiment")
    if list(programs) == ["crossfit"] and not merged:
        revisions, sk, mappings = NESTING, "sk775", {"crossfit": "tr33"}
    elif len(programs) == 1 and programs[0] in PAIRED_EXAMPLES and not merged:
        revisions, sk, mappings = PAIRED, "sk779", {programs[0]: "tr36"}
    elif len(programs) == 1 and programs[0] in RANKING_EXAMPLES and not merged:
        revisions, sk, mappings = RANKING, "sk806", {programs[0]: "tr51"}
    elif len(programs) == 1 and programs[0] in STANDALONE and not merged:
        revisions, sk, tr = STANDALONE[programs[0]]
        mappings = {programs[0]: tr}
    elif list(programs) == ["fixed_recall"] and not merged:
        revisions, sk, mappings = RECALL, "sk800", {"fixed_recall": "tr49"}
    elif len(programs) == 1 and programs[0] in RECENT_EXAMPLES and not merged:
        revisions, sk, mappings = BUDGETS, "sk793", {programs[0]: "tr49"}
    elif set(programs) <= set(EXPERIMENTS):
        revisions = MERGED if merged else REVISIONS
        sk = "skMerged" if merged else "sk773"
        mappings = dict.fromkeys(programs, "trMerged") if merged else EXPERIMENTS
    else:
        raise ValueError("Run each standalone example on its own pinned revisions")
    variants = list(dict.fromkeys(mappings[entry] for entry in programs))
    for key in [sk, *variants]:
        code = key[:2].upper()
        prepare(code, {"revision": revisions[key]}, root / key, sources[code])

    template = EXAMPLES / "updates"
    manifest = (template / "Cargo.toml").read_text()
    if manifest.count("../pinned/tr") != 1 or manifest.count("../pinned/sk") != 1:
        raise ValueError("Check the shared dependency manifest")
    packages = {}
    for key in variants:
        app = root / ("lab-" + key)
        dest = app / "src" / "bin"
        dest.mkdir(parents=True)
        contents = manifest.replace("../pinned/sk", "../" + sk).replace("../pinned/tr", "../" + key)
        (app / "Cargo.toml").write_text(contents)
        if key in {"tr49", "tr51", "tr63", "tr64"}:
            lock = (EXAMPLES / "previews" / "budgets.lock").read_bytes()
        else:
            lock = (template / "Cargo.lock").read_bytes()
            if key == "tr36":
                lock = paired_lock(lock)
        (app / "Cargo.lock").write_bytes(lock)
        for name in programs:
            if mappings[name] != key:
                continue
            sources_for_bin = [name]
            if name == "fixed_precision":
                sources_for_bin.append("precision_draws")
            for stem in sources_for_bin:
                source = EXAMPLES / "previews" / (stem + ".rs")
                if not source.is_file() or source.resolve() != source:
                    raise ValueError(f"Unsafe or missing source file {source.name}")
                shutil.copyfile(source, dest / source.name)
            packages[name] = app
    return packages


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--tr", type=Path, help="Local repository with the TabRivet commit(s)")
    p.add_argument("--sk", type=Path, help="Local repository with the Scikit-learn in Rust commit")
    p.add_argument("--offline", action="store_true", help="Use local repositories and cached crates")
    p.add_argument("--example", choices=[*EXPERIMENTS, "crossfit", *RECENT_EXAMPLES, *PAIRED_EXAMPLES, *RANKING_EXAMPLES, *STANDALONE], help="Restrict the checks to one binary")
    p.add_argument("--merged", action="store_true", help="Use one pinned pair after all three merges")
    args = p.parse_args(argv)
    if args.merged and args.example in {"crossfit", *RECENT_EXAMPLES, *PAIRED_EXAMPLES, *RANKING_EXAMPLES, *STANDALONE}:
        p.error(f"{args.example} requires its own revisions. Omit --merged for this example")
    if args.offline and (args.tr is None or args.sk is None):
        p.error("--offline needs --tr and --sk")
    examples = [args.example] if args.example else list(EXPERIMENTS)
    with tempfile.TemporaryDirectory(prefix="rust-lab-extensions-") as tmp:
        root = Path(tmp).resolve()
        paths = assemble(root, examples, {"TR": args.tr, "SK": args.sk}, merged=args.merged)
        env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), RAYON_NUM_THREADS="2")
        for name in examples:
            cmd = ["cargo", "run", "--release", "--locked", "-j", "2", "--bin", name]
            if args.offline:
                cmd.append("--offline")
            if name in {"tabrivet", "crossfit", "vocabulary", "budgets", "crossed"}:
                cmd.extend(["--", str(root / "invented")])
            subprocess.run(cmd, cwd=paths[name], check=True, env=env)


if __name__ == "__main__":
    main()
