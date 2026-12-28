#!/usr/bin/env python3
"""Export the two synthetic exercises from Field Note 16 with exact recall counts."""

import argparse
import csv
import sys
from fractions import Fraction
from itertools import product

# Each tuple contains (true class, support, correct A, correct B).
GROUPS = {
    7: ((4, 6, 6, 2), (17, 1, 0, 1)),
    23: ((4, 3, 2, 0), (17, 2, 2, 1)),
    91: ((4, 3, 2, 1), (91, 1, 0, 1)),
    105: ((17, 1, 0, 1), (91, 2, 1, 2)),
}
CLASSES = (4, 17, 91)

# Rounded observations from the locked Rust run. The CSV recalculates both
# accuracies from hits. Use verify_extensions.py --example balanced to retrain.
LOSSES = (
    "0.382761",
    "0.265483",
    "0.215363",
    "0.186998",
    "0.169119",
    "0.156219",
    "0.146551",
    "0.139208",
)


def mean_recall(hits, support):
    if not all(support):
        return None
    return sum(Fraction(h, n) for h, n in zip(hits, support)) / len(support)


def number(value):
    return "" if value is None else f"{float(value):.12f}"


def checkpoints(stream):
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(
        [
            "epoch",
            "log_loss",
            "n0",
            "n1",
            "n2",
            "correct0",
            "correct1",
            "correct2",
            "accuracy",
            "balanced_accuracy",
        ]
    )
    support = (80, 22, 4)
    for epoch, loss in enumerate(LOSSES, 1):
        hits = (80, 12, 4) if epoch == 1 else (80, 22, 0)
        accuracy = Fraction(sum(hits), sum(support))
        writer.writerow(
            [
                epoch,
                loss,
                *support,
                *hits,
                number(accuracy),
                number(mean_recall(hits, support)),
            ]
        )


def draws(stream):
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(
        [
            "draw",
            "group1",
            "group2",
            "group3",
            "group4",
            "rows",
            "n4",
            "n17",
            "n91",
            "a4",
            "a17",
            "a91",
            "b4",
            "b17",
            "b91",
            "accuracy_B_minus_A",
            "balanced_B_minus_A",
            "balanced_outcome_B",
        ]
    )
    for i, order in enumerate(product(GROUPS, repeat=4), 1):
        blocks = [row for group in order for row in GROUPS[group]]
        n, a, b = (
            [sum(row[col] for row in blocks if row[0] == label) for label in CLASSES]
            for col in (1, 2, 3)
        )
        accuracy = Fraction(sum(b) - sum(a), sum(n))
        delta = mean_recall([hb - ha for ha, hb in zip(a, b)], n)
        state = "undefined"
        if delta is not None:
            state = "win" if delta > 0 else "loss" if delta < 0 else "tie"
        writer.writerow(
            [i, *order, sum(n), *n, *a, *b, number(accuracy), number(delta), state]
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("table", choices=["checkpoints", "draws"])
    options = parser.parse_args()
    {"checkpoints": checkpoints, "draws": draws}[options.table](sys.stdout)
