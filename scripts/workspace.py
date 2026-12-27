#!/usr/bin/env python3
"""Check capacity before preparing a private competition directory. No downloads."""

import argparse
import json
import os
import shutil
import stat
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GIB = 1024**3
RESERVE = 20 * GIB
CAP = 48 * GIB


def footprint(row):
    packed, raw = row["archive"], row["extracted"]
    if not packed or not raw or packed <= 300 or raw <= 300:
        return None
    return packed + 2 * raw


def storage(row, budget=CAP):
    required = footprint(row)
    if required is None:
        return "Unknown"
    if required > budget:
        return "Over budget"
    if required > budget / 2:
        return "Stage"
    return "Fits"


def location(env):
    mount, base = (env.get(k, "") for k in ("RUST_LAB_MOUNT", "RUST_LAB_DIR"))
    if not mount or not base:
        raise ValueError("Set RUST_LAB_MOUNT and RUST_LAB_DIR first.")
    volume, folder = Path(mount).resolve(strict=True), Path(base).resolve()
    if not volume.is_mount() or volume.stat().st_dev == Path("/").stat().st_dev:
        raise ValueError("A separate mounted volume is required.")
    if volume not in folder.parents or ROOT in folder.parents or folder == ROOT:
        raise ValueError(
            "Use a dedicated directory under the mounted volume outside the repository."
        )
    return volume, folder


def prepare(volume, folder, slug, sections):
    if slug and (Path(slug).name != slug or slug in (".", "..")):
        raise ValueError("Invalid competition slug.")
    for name in sections:
        path = folder / name
        if slug:
            path = path / slug
        if (
            not volume.is_mount()
            or path.resolve() != path
            or volume not in path.parents
            or volume.stat().st_dev == Path("/").stat().st_dev
        ):
            raise ValueError("Volume changed or symlink in output path.")
        path.mkdir(exist_ok=True, parents=True, mode=stat.S_IRWXU)
        print(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("slug", nargs="?")
    parser.add_argument(
        "--prepare",
        action="store_true",
        help="Create private directories if checks pass.",
    )
    args = parser.parse_args()
    volume, folder = location(os.environ)
    free = shutil.disk_usage(volume).free
    budget = min(CAP, max(0, free - RESERVE))
    print(
        f"Free {free / GIB:.2f} GiB • reserve {RESERVE / GIB:g} GiB • run budget {budget / GIB:.2f} GiB"
    )
    if not budget:
        raise ValueError("Reserve would be exhausted.")
    if args.slug:
        data = json.loads((ROOT / "docs/data/competitions.json").read_text())
        row = next((r for r in data["rows"] if r["slug"] == args.slug), None)
        if not row:
            raise ValueError(
                "Unknown competition. Check the exact slug in the catalog."
            )
        need = footprint(row)
        print(row["title"], storage(row, budget), row["access"], row.get("note", ""))
        if need is None or need > budget:
            raise ValueError("Size unverified or larger than the working budget.")
        print(
            f"Modeled space {need / 2**20:.2f} MiB. Check current files, rules and entry status on Kaggle."
        )
        now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        if args.prepare and (
            row["access"] == "Hold"
            or min(row["entry"] or row["deadline"], row["deadline"]) <= now
        ):
            raise ValueError(
                "Entry on hold or cutoff passed. Review the catalog before preparing."
            )
    if args.prepare:
        prepare(volume, folder, args.slug, ["datasets", "runs", "cache", "tmp"])


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError) as exc:
        raise SystemExit(str(exc))
