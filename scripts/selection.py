#!/usr/bin/env python3
"""Reproduce the selection example by counting equally likely outcomes with integers."""

import csv
from decimal import Decimal, localcontext
from math import comb
import sys


def counts(cases, attempts):
    """Return total outcomes, total winning hits, and outcomes reaching 70 percent."""
    if type(cases) is not int or type(attempts) is not int or not (1 <= cases <= 200 and 1 <= attempts <= 100):
        raise ValueError("Expected 1 to 200 cases and 1 to 100 attempts")
    # The maximum is exactly k when every forecast scores <= k but at least one scores k.
    cutoff = (7 * cases + 9) // 10
    weighted_hits = reaching = cumulative = previous = 0
    for hits in range(cases + 1):
        cumulative += comb(cases, hits)
        all_below_or_equal = cumulative ** attempts
        ways = all_below_or_equal - previous
        weighted_hits += ways * hits
        if hits >= cutoff:
            reaching += ways
        previous = all_below_or_equal
    if previous != 1 << (cases * attempts):
        raise ArithmeticError("Incomplete outcome count")
    return previous, weighted_hits, reaching


def export(stream):
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(["cases", "attempts", "correct_for_70_percent", "probability_at_least_70_percent",
                     "expected_selected_accuracy", "expected_fresh_accuracy", "selection_gap"])
    with localcontext() as context:
        context.prec = 32
        for n in (20, 40, 100, 200):
            for m in range(1, 101):
                ways, hits, reaching = counts(n, m)
                selected = Decimal(hits) / (n * ways)
                chance = Decimal(reaching) / ways
                writer.writerow([n, m, (7 * n + 9) // 10, f"{chance:.16g}", f"{selected:.16g}",
                                 "0.5", f"{selected - Decimal('0.5'):.16g}"])


if __name__ == "__main__":
    export(sys.stdout)
