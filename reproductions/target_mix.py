"""Exact synthetic check for comparing fixed predictions at a new group mix.

Run from the repository root with Python 3.10+.
    python3 reproductions/target_mix.py
"""
from fractions import Fraction
from itertools import product
from math import sqrt


def standardized_mse(rows, target):
    """Each tuple contains a stratum and two errors on the same observation."""
    totals = {}
    for group, a, b in rows:
        count, aa, bb = totals.get(group, (0, 0, 0))
        totals[group] = count + 1, aa + a * a, bb + b * b
    if any(w < 0 for w in target.values()) or sum(target.values()) <= 0:
        raise ValueError("Invalid target masses")
    result = [Fraction(), Fraction()]
    for group, mass in target.items():
        if not mass:
            continue
        if group not in totals:
            raise ValueError("No observations for a requested stratum")
        count, *errors = totals[group]
        for i, loss in enumerate(errors):
            result[i] += Fraction(mass * loss, count * sum(target.values()))
    return tuple(result)


if __name__ == "__main__":
    sample = [("short", 1, 2)] * 3 + [("long", 4, 3)]
    for weights, expected in [
        ((3, 1), (Fraction(19, 4), Fraction(21, 4))),
        ((1, 1), (Fraction(17, 2), Fraction(13, 2))),
    ]:
        scores = standardized_mse(sample, dict(zip(("short", "long"), weights)))
        assert scores == expected
        print(weights, "RMSE", *(round(sqrt(x), 6) for x in scores))

    # Independent oracle. Repeat each short row u times and the long row
    # 3*v times to obtain a short-to-long mass ratio of u to v.
    for u, v in product(range(9), repeat=2):
        if not u + v:
            continue
        copies = sample[:3] * u + sample[3:] * (3 * v)
        expected = tuple(Fraction(sum(row[i] ** 2 for row in copies), len(copies))
                         for i in (1, 2))
        for rows in (sample, sample[::-1]):
            assert standardized_mse(rows, {"short": u, "long": v}) == expected
    for invalid in ({"short": -1, "long": 2}, {"short": 0}, {"unseen": 1}):
        try:
            standardized_mse(sample, invalid)
        except ValueError:
            continue
        raise AssertionError(invalid)
    print("Verified 80 mixes in both input orders and three invalid cases.")
