#!/usr/bin/env python3
"""Enumerate a small, sparse two-factor study with literal copies of the readings."""

import csv
import itertools
import math
import sys
from collections import Counter

# Minutes for an invented session, forecast by the incumbent and the candidate.
ROWS = (
    ("A", "X", 30, 35, 32),
    ("A", "X", 30, 35, 32),
    ("A", "Y", 30, 34, 32),
    ("B", "X", 30, 31, 32),
    ("B", "Y", 30, 31, 32),
    ("B", "Z", 30, 33, 32),
    ("C", "Y", 30, 31, 32),
    ("C", "Z", 30, 31, 32),
    ("C", "Z", 30, 31, 32),
)
AXES = ("ABC", "XYZ")
ROLES = ("train", "new_depot", "new_family", "both_new")


def check(left, right, width):
    for vals, choices in zip((left, right), AXES, strict=True):
        if not isinstance(vals, str) or len(vals) != width or not set(vals) <= set(choices):
            raise ValueError("Unexpected depot or charger family")


def plan(site, model):
    """Return four disjoint lists of zero-based row ids."""
    check(site, model, 1)
    return {
        role: tuple(k for k, (i, j, *_) in enumerate(ROWS) if (i == site) + 2 * (j == model) == state)
        for state, role in enumerate(ROLES)
    }


def evaluate(sites, models):
    """Readings from one intersection stay together through repetitions."""
    check(sites, models, 3)
    rows = [r for pair in itertools.product(sites, models) for r in ROWS if r[:2] == pair]
    cells = {(i, j) for i, j, *_ in ROWS}
    copies = sum(pair in cells for pair in itertools.product(sites, models))
    n = len(rows)
    result = {"depots": sites, "families": models, "pair_copies": copies, "readings": n}
    if not n:
        return {**result, "mae_gain": None, "rmse_gain": None, "mae": "empty", "rmse": "empty"}
    totals = []
    for k in (3, 4):
        errors = [abs(r[k] - r[2]) for r in rows]
        totals.append((sum(errors), sum(x * x for x in errors)))
    (ma, sa), (mb, sb) = totals

    def sign(before, after):
        return "better" if before > after else "worse" if before < after else "tie"

    # Count wins exactly. Round only when displaying changes in minutes.
    return {
        **result,
        "mae_gain": (ma - mb) / n,
        "rmse_gain": math.sqrt(sa / n) - math.sqrt(sb / n),
        "mae": sign(ma, mb),
        "rmse": sign(sa, sb),
    }


def draws():
    for selection in itertools.product(*[itertools.product(ids, repeat=3) for ids in AXES]):
        yield evaluate(*map("".join, selection))


def records(mode):
    if mode == "draws":
        yield from draws()
    elif mode == "sessions":
        for n, (site, model, actual, a, b) in enumerate(ROWS, 1):
            yield {
                "session": n,
                "depot": site,
                "family": model,
                "actual": actual,
                "before": a,
                "after": b,
            }
    elif mode == "splits":
        for site, model in itertools.product(*AXES):
            roles = plan(site, model)
            yield {"depot": site, "family": model, **{role: len(v) for role, v in roles.items()}}
    elif mode == "summary":
        counts = Counter((d["mae"], d["rmse"]) for d in draws())
        for (ma, rm), count in sorted(counts.items()):
            yield {"mae": ma, "rmse": rm, "draws": count}
    else:
        raise ValueError("Use sessions, splits, draws or summary")


def export(stream, mode):
    rows = list(records(mode))
    w = csv.DictWriter(stream, fieldnames=list(rows[0]), lineterminator="\n")
    w.writeheader()
    w.writerows(rows)


if __name__ == "__main__":
    export(sys.stdout, sys.argv[1] if sys.argv[1:] else "summary")
