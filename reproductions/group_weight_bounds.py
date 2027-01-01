"""Check scikit-learn-in-rust #1117 on small synthetic group scores.

Run with Python 3.10+ using python3 reproductions/group_weight_bounds.py.
Each signed difference is one group's change, with positive meaning better.
"""
from fractions import Fraction
from itertools import product


def bounds(changes, ratio):
    """Return exact endpoints for rational inputs, with weights in [1, ratio]."""
    values = sorted(map(Fraction, changes))
    cap = Fraction(ratio)
    if not values or cap < 1:
        raise ValueError("Supply at least one group and a ratio of at least one")

    total = sum(values)

    def candidates(order):
        # Raising a weight moves the mean toward that observation. At a
        # minimum, only values below the mean need the larger weight.
        prefix = 0
        yield total / len(values)
        for count, change in enumerate(order, start=1):
            prefix += change
            yield (total + (cap - 1) * prefix) / (len(values) + (cap - 1) * count)

    return min(candidates(values)), max(candidates(reversed(values)))


def brute_force(values, cap):
    """Enumerate every endpoint assignment independently of ordering."""
    means = [
        sum(Fraction(x) * w for x, w in zip(values, weights)) / sum(weights)
        for weights in product((1, cap), repeat=len(values))
    ]
    return min(means), max(means)


if __name__ == "__main__":
    assert bounds([-3, 1, 3], 2) == (Fraction(-1, 2), 1)
    assert bounds([1, 2, 3], 2) == (Fraction(7, 4), Fraction(9, 4))
    checked = 0
    for size in range(1, 5):
        for scores in product((-2, 0, 1), repeat=size):
            for ratio in (1, Fraction(3, 2), 2, 10):
                assert bounds(scores, ratio) == brute_force(scores, ratio)
                checked += 1
    print(f"Verified {checked} cases against exhaustive enumeration.")
