#!/usr/bin/env python3
"""Print the eight pump records, every within-site comparison or all paired resamples."""
import argparse
import csv
import itertools
import sys
from fractions import Fraction
from typing import NamedTuple


class Pump(NamedTuple):
    name: str
    day: int
    failed: bool
    a: int
    b: int


NORTH = (
    Pump("N1", 1, True, 5, 2),
    Pump("N2", 1, False, 5, 1),
    Pump("N3", 1, True, 4, 2),
    Pump("N4", 3, True, 3, 4),
    Pump("N5", 4, False, 1, 3),
)
SOUTH = (
    Pump("S1", 2, True, 1, 4),
    Pump("S2", 3, False, 3, 3),
    Pump("S3", 4, True, 2, 1),
)


def earlier(x, y):
    """Follow-up ends after any failures on the same day."""
    if x.day > y.day or (x.day == y.day and not x.failed):
        x, y = y, x
    if not x.failed or (x.day == y.day and y.failed):
        return None
    return x, y


def twice(a, b):
    return int(a >= b) + int(a > b)


def compare(rows):
    n = a = b = 0
    for pair in itertools.combinations(rows, 2):
        ordered = earlier(*pair)
        if ordered:
            x, y = ordered
            n += 1
            a += twice(x.a, y.a)
            b += twice(x.b, y.b)
    return n, a, b


def combine(left, right, *, equal_sites):
    p, a, b = left
    q, c, d = right
    if equal_sites:
        if not p or not q:
            return None
        return Fraction(a*q + c*p, 4*p*q), Fraction(b*q + d*p, 4*p*q)
    if not p + q:
        return None
    return Fraction(a+c, 2*(p+q)), Fraction(b+d, 2*(p+q))


def records(out):
    out.writerow(["pump", "day", "failed", "risk_A", "risk_B"])
    for row in NORTH + SOUTH:
        out.writerow([row.name, row.day, int(row.failed), row.a, row.b])


def comparisons(out):
    out.writerow(["first", "second", "earlier_failure", "credit_A", "credit_B"])
    for site in (NORTH, SOUTH):
        for x, y in itertools.combinations(site, 2):
            order = earlier(x, y)
            if order is None:
                out.writerow([x.name, y.name, "", "", ""])
            else:
                f, other = order
                out.writerow([x.name, y.name, f.name, twice(f.a, other.a)/2, twice(f.b, other.b)/2])


def selections(site):
    for sample in itertools.product(site, repeat=len(site)):
        yield " ".join(row.name for row in sample), compare(sample)


def result(delta, denominator):
    if not denominator:
        return "undefined"
    return "B" if delta > 0 else "A" if delta < 0 else "tie"


def draws(out):
    """Keep integer sufficient statistics so every fraction can be reconstructed exactly."""
    out.writerow([
        "draw", "north", "south", "pairs_N", "twice_A_N", "twice_B_N",
        "pairs_S", "twice_A_S", "twice_B_S", "equal_sites", "equal_pairs",
    ])
    right = list(selections(SOUTH))
    i = 0
    for left, (p, a, b) in selections(NORTH):
        for site, (q, c, d) in right:
            i += 1
            # Avoid rounding away ties and flag missing denominators explicitly.
            out.writerow([
                i, left, site, p, a, b, q, c, d,
                result((b-a)*q + (d-c)*p, p*q), result(b-a+d-c, p+q),
            ])


if __name__ == "__main__":
    commands = {"pumps": records, "pairs": comparisons, "draws": draws}
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=commands)
    commands[parser.parse_args().mode](csv.writer(sys.stdout, lineterminator="\n"))
