#!/usr/bin/env python3
"""Write the public score register to stdout, one row per scored submission."""
import csv
import json
import re
import sys
from decimal import Decimal
from pathlib import Path

if __package__:
    from . import reproduce
else:
    import reproduce

RESULTS = Path(__file__).resolve().parents[1] / "docs/data/results.json"
REPORTS = {
    "attrition-01": ("TR-11", "SK-754"),
    "secom-02": ("TR-12", "SK-755"),
    "strela-03": ("TR-13", "SK-756"),
    "house-04": ("TR-14", "SK-757"),
    "space-05": ("TR-15", "SK-758"),
    "dal-06": ("TR-16", "SK-759"),
    "hack-07": ("TR-17", "SK-760"),
    "bank-08": ("TR-18", "SK-761"),
    "delay-09": ("TR-19", "SK-762"),
    "thermal-10": ("TR-20", "SK-763"),
}
FIELDS = (
    "competition", "metric", "direction", "entry", "public_score", "public_leader",
    "gap_to_leader", "team_best", "team_rank", "teams", "board_utc", "standings",
    "lab_report", "tabrivet_issue", "scikit_learn_rust_issue",
)


def rows(results):
    projects, cases = reproduce.manifest()

    def issue(key):
        project, number = cases[key]["id"].split("-")
        return f"https://github.com/{projects[project]['repository']}/issues/{number}"

    for row in results:
        key = row["id"]
        tr, sk = REPORTS[key]
        slug = row["competition"]
        if not re.fullmatch(r"[\w-]+", slug):
            raise ValueError("Invalid competition slug")
        scale = Decimal(1).scaleb(-row["precision"])
        sign = {"higher": 1, "lower": -1}[row["direction"]]
        first = Decimal(str(row["publicLeader"])).quantize(scale)
        scores = [
            (entry["name"], Decimal(str(entry["publicScore"])).quantize(scale))
            for kind in ("models", "blends", "otherEntries")
            for entry in row.get(kind, [])
            if entry["publicScore"] is not None
        ]
        best = max(scores, key=lambda pair: sign * pair[1])[1]
        for name, score in scores:
            gap = sign * (first - score)
            if not gap.is_finite() or gap < 0:
                raise ValueError(f"Inconsistent public standings for {key}")
            cells = (
                row["title"], row["metric"], row["direction"], name, score, first,
                abs(gap), "yes" if score == best else "no",
                row["place"] if score == best else "", row["teams"], row["boardAt"],
                f"https://www.kaggle.com/competitions/{slug}/leaderboard",
                f"https://dmoliveira.github.io/kaggle-rust-lab/journal.html#{key}",
                issue(tr), issue(sk),
            )
            if any(isinstance(value, str) and value.lstrip().startswith(("=", "+", "-", "@"))
                   for value in cells):
                raise ValueError("Unsafe spreadsheet cell")
            yield cells


def export(stream):
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(FIELDS)
    writer.writerows(rows(json.loads(RESULTS.read_text(encoding="utf-8"), parse_float=Decimal)))


if __name__ == "__main__":
    export(sys.stdout)
