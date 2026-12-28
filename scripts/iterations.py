#!/usr/bin/env python3
"""Derive public progress from dated score observations, including misses and ties."""
import csv
import json
import sys
from datetime import datetime
from decimal import ROUND_DOWN, Decimal
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / "docs" / "data" / "results.json"
COLUMNS = (
    "board_utc", "competition", "entry", "library", "metric", "direction",
    "previous_best", "candidate", "change", "new_best", "public_first",
    "remaining_gap", "team_rank", "teams", "board",
)
LIBRARIES = ("TabRivet", "Scikit-learn in Rust", "Combined")


def best_by_column(event):
    """Use every reviewed version while retaining the original paired experiments."""
    sign = {"higher": 1, "lower": -1}[event["direction"]]
    names = {item["name"]: item["library"] for item in event.get("iterations", [])}
    models = [(m["name"], m) for m in event["models"]]
    models += [("Combined", m) for m in event.get("blends", [])]
    models += [(names[m["name"]], m) for m in event.get("otherEntries", []) if m["name"] in names]
    return [
        max(
            (m["publicScore"] for key, m in models if key == col and m["publicScore"] is not None),
            key=lambda v: sign * v, default=None,
        )
        for col in LIBRARIES
    ]


def history(event):
    """Check the chronological path. A lower error and a higher AUC both yield positive gains."""
    path = event.get("iterations", [])
    names = [r["name"] for r in path]
    records = {r["name"]: r for r in event.get("otherEntries", [])}
    if len(set(names)) != len(names) or len(records) != len(event.get("otherEntries", [])):
        raise ValueError("Ambiguous entry")
    if not set(names) <= set(records):
        raise ValueError("Missing entry")
    sign = {"higher": 1, "lower": -1}[event["direction"]]
    # A host can reveal more digits after closing. Preserve exactly what was
    # visible when we decided to submit, including the precision of the leader.
    current_unit = Decimal(1).scaleb(-event["precision"])
    snapshot = event.get("iterationSnapshot")
    precision = current_unit
    observed = {}
    if snapshot is not None:
        if set(snapshot) != {"precision", "scores"} or not 0 < snapshot["precision"] < event["precision"]:
            raise ValueError("Invalid snapshot precision")
        precision = Decimal(1).scaleb(-snapshot["precision"])
        observed = snapshot["scores"]
        submitted = [m for m in event["models"] + event.get("blends", []) + list(records.values())
                     if m.get("publicScore") is not None]
        if len(observed) != len(submitted) or set(observed) != {m["name"] for m in submitted}:
            raise ValueError("Incomplete iteration snapshot")

    def number(n, unit=precision):
        x = Decimal(str(n))
        if not x.is_finite() or x != x.quantize(unit):
            raise ValueError("Unexpected score precision")
        return x.quantize(unit)

    def original(m):
        score = number(m["publicScore"], current_unit)
        if snapshot is None:
            return score
        then = number(observed[m["name"]])
        if then != score.quantize(precision, rounding=ROUND_DOWN):
            raise ValueError("Changed score at recorded precision")
        return then

    previous = event["models"] + event.get("blends", [])
    previous += [r for name, r in records.items() if name not in names]
    best = max((original(m) for m in previous if m["publicScore"] is not None),
               key=lambda q: sign * q)
    last = None
    for row in path:
        if set(row) != {"at", "name", "library", "rank", "teams", "leader"}:
            raise ValueError("Unexpected public fields")
        at = datetime.fromisoformat(row["at"].replace("Z", "+00:00"))
        if not row["at"].endswith("Z") or (last and at <= last):
            raise ValueError("Dates must increase")
        last = at
        if row["library"] not in LIBRARIES or not 1 <= row["rank"] <= row["teams"]:
            raise ValueError("Invalid public metadata")
        score = original(records[row["name"]])
        first = number(row["leader"])
        gain = sign * (score - best)
        new_best = score if gain > 0 else best
        gap = sign * (first - new_best)
        if gap < 0 or (row["rank"] == 1 and gap != 0):
            raise ValueError("Inconsistent public standing")
        yield dict(zip(COLUMNS, [
            row["at"], event["title"], row["name"], row["library"], event["metric"],
            event["direction"], best, score, gain.copy_abs() if gain == 0 else gain, new_best,
            first, gap.copy_abs(), row["rank"], row["teams"],
            f"https://www.kaggle.com/competitions/{event['competition']}/leaderboard",
        ], strict=True))
        best = new_best
    if last and last > datetime.fromisoformat(event["boardAt"].replace("Z", "+00:00")):
        raise ValueError("Leaderboard snapshot predates the most recent iteration")
    column_best = max((number(v, current_unit) for v in best_by_column(event) if v is not None),
                      key=lambda x: sign * x)
    if best != column_best.quantize(precision, rounding=ROUND_DOWN):
        raise ValueError("The best score is missing from its column")


def chronological(events):
    return sorted([r for e in events for r in history(e)], key=lambda r: r["board_utc"])


def export(stream):
    events = json.loads(DATA.read_text(encoding="utf-8"), parse_float=Decimal)
    writer = csv.DictWriter(stream, fieldnames=COLUMNS, lineterminator="\n")
    writer.writeheader()
    for r in chronological(events):
        if any(isinstance(v, str) and v.lstrip().startswith(("=", "-", "+", "@")) for v in r.values()):
            raise ValueError("Unsafe spreadsheet cell")
        writer.writerow(r)


if __name__ == "__main__":
    export(sys.stdout)
