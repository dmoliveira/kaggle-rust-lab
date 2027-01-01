"""Exact checks for pair-weighted ROC AUC on integer days. No external data."""
from fractions import Fraction
from itertools import product


def pairs(rows):
    for t, y, score in rows:
        if y == 1:
            for u, other, value in rows:
                if other == 0:
                    yield t, u, int(score > value) * 2 + int(score == value)


def local_auc(rows, width, *, weighted=False):
    """Return AUC, eligible pair count and total pair weight."""
    if type(width) is not int or width <= 0:
        raise ValueError("width must be a positive integer")
    numerator = count = total = 0
    for t, u, credit in pairs(rows):
        distance = abs(t - u)
        if distance < width:
            weight = width - distance if weighted else 1
            numerator += weight * credit
            total += weight
            count += 1
    return (Fraction(numerator, 2 * total) if total else None), count, total


def shifted_blocks(rows, width):
    """Pool pair credits over all block origins before dividing."""
    numerator = total = 0
    for offset in range(width):
        for t, u, credit in pairs(rows):
            if (t + offset) // width == (u + offset) // width:
                numerator += credit
                total += 1
    return (Fraction(numerator, 2 * total) if total else None), total


if __name__ == "__main__":
    # Day, binary outcome, score. Day 3 and day 0 are exactly one width apart.
    sample = [(0, 1, 4), (0, 0, 4), (1, 0, 3), (3, 1, 2)]
    assert local_auc(sample, 3) == (Fraction(1, 2), 3, 3)
    assert local_auc(sample, 3, weighted=True) == (Fraction(7, 12), 3, 6)
    assert local_auc(sample, 4) == (Fraction(3, 8), 4, 4)
    assert local_auc([(0, 1, 4), (3, 0, 1)], 3) == (None, 0, 0)
    checks = 0
    for scores in product(range(3), repeat=4):
        for labels in product(range(2), repeat=4):
            rows = list(zip([-3, -3, -2, 0], labels, scores))
            for width in range(1, 6):
                auc, count, mass = local_auc(rows, width, weighted=True)
                assert (auc, mass) == shifted_blocks(rows[::-1], width)
                assert count == local_auc(rows, width)[1]
                checks += 1
    print("Verified", checks, "comparisons against explicit block shifts")
