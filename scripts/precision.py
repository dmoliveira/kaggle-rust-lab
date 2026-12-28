#!/usr/bin/env python3
"""Recreate the 12 invented forecasts and all 256 paired draws in Field Note 17."""

import argparse
import csv
import sys
from fractions import Fraction
from itertools import groupby, product

# Each record contains a stockout flag and two integer scores out of 100.
STORES = {
    "N": ((1, 90, 90), (0, 80, 30), (0, 70, 10)),
    "E": ((1, 60, 80), (0, 50, 80), (0, 45, 20)),
    "S": ((1, 30, 70), (0, 20, 10), (0, 10, 10)),
    "W": ((0, 95, 50), (0, 85, 40), (0, 65, 25)),
}


def precision(rows, column):
    """Include all members of a tie in the same precision calculation."""
    seen = hits = 0
    total = Fraction()
    ranked = sorted(rows, key=lambda r: -r[column])
    for _, group in groupby(ranked, key=lambda r: r[column]):
        block = list(group)
        added = sum(row[0] for row in block)
        hits += added
        seen += len(block)
        total += added * Fraction(hits, seen)
    return total / hits if hits else None


def forecasts(stream):
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(["store", "item", "stockout", "score_A", "score_B"])
    for store, rows in STORES.items():
        for item, row in enumerate(rows, 1):
            writer.writerow([store, item, *row])


def draws(stream):
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(["draw", "stores", "stockouts", "AP_A", "AP_B", "B_minus_A", "result_B"])
    for i, order in enumerate(product(STORES, repeat=4), 1):
        rows = [r for key in order for r in STORES[key]]
        a, b = precision(rows, 1), precision(rows, 2)
        count = sum(r[0] for r in rows)
        if not count:
            writer.writerow([i, "".join(order), 0, "", "", "", "unsupported"])
            continue
        state = "win" if b > a else "loss" if b < a else "tie"
        values = [f"{float(v):.12f}" for v in (a, b, b - a)]
        writer.writerow([i, "".join(order), count, *values, state])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("table", choices=["forecasts", "draws"])
    {"forecasts": forecasts, "draws": draws}[parser.parse_args().table](sys.stdout)
