#!/usr/bin/env python3
"""Reduce Meta Kaggle Competitions.csv to dated, public facts for review."""

import argparse
import csv
import json
import sys
from datetime import datetime, timezone
from pathlib import Path


def stamp(v):
    if not v:
        return None
    return datetime.strptime(v, "%m/%d/%Y %H:%M:%S").strftime("%Y-%m-%dT%H:%M:%SZ")


def select(source, asof):
    csv.field_size_limit(100_000_000)
    seen = set()
    for r in csv.DictReader(line.replace("\x00", "") for line in source):
        end = stamp(r["DeadlineDate"])
        start = stamp(r["EnabledDate"])
        if not start or start > asof or not end or end <= asof:
            continue
        slug = r["Slug"]
        if not slug or slug.lower() in seen:
            raise ValueError(f"Duplicate or blank slug {slug!r}")
        seen.add(slug.lower())
        yield {
            "slug": slug,
            "title": " ".join(r["Title"].split()),
            "category": r["HostSegmentTitle"],
            "start": start,
            "deadline": end,
            "entry": stamp(r["ProhibitNewEntrantsDeadlineDate"]),
            "teams": int(r["TotalTeams"] or 0),
            "maxTeam": int(r["MaxTeamSize"] or 0),
            "daily": int(r["MaxDailySubmissions"] or 0),
            "archive": int(r["TotalCompressedBytes"] or 0) or None,
            "extracted": int(r["TotalUncompressedBytes"] or 0) or None,
            "notebook": r["OnlyAllowKernelSubmissions"].lower() == "true",
            "metric": r["EvaluationAlgorithmName"].strip() or None,
            "reward": r["RewardType"],
            "amount": float(r["RewardQuantity"] or 0),
            "tier": r["CanQualifyTiers"].lower() == "true",
        }


def fingerprint(rows):
    result = 0
    for character in "|".join(sorted(r["slug"].lower() for r in rows)):
        result = (result * 31 + ord(character)) % 2**32
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file", type=Path)
    parser.add_argument(
        "--as-of", default=datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    )
    args = parser.parse_args()
    datetime.strptime(args.as_of, "%Y-%m-%dT%H:%M:%SZ")
    with args.file.open(encoding="utf-8-sig", newline="") as source:
        rows = sorted(select(source, args.as_of), key=lambda x: x["deadline"])
    print(
        f"{len(rows)} candidates, directory check {fingerprint(rows)}", file=sys.stderr
    )
    json.dump(rows, sys.stdout, indent=1, ensure_ascii=False)
    print()


if __name__ == "__main__":
    main()
