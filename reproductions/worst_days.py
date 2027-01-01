"""Small integer oracle for scikit-learn in Rust #1121."""
from fractions import Fraction
from itertools import accumulate, combinations_with_replacement, product


def margins(before, after):
    """Positive means a smaller loss for the candidate's own k worst days."""
    if not before or len(before) != len(after):
        raise ValueError("two nonempty samples of equal size required")
    left = accumulate(sorted(before, reverse=True))
    right = accumulate(sorted(after, reverse=True))
    return [Fraction(a - b, k) for k, (a, b) in enumerate(zip(left, right), 1)]


def wins_at_all_thresholds(before, after):
    # The excess cost is piecewise linear between adjacent observed values.
    def excess(days, threshold):
        return sum(max(0, loss - threshold) for loss in days)

    return all(excess(before, t) >= excess(after, t) for t in set(before) | set(after))


if __name__ == "__main__":
    base = [9, 5, 1, 1]
    assert margins(base, [8, 4, 2, 0]) == [1, 1, Fraction(1, 3), Fraction(1, 2)]
    assert margins(base, [10, 2, 1, 0]) == [-1, 1, Fraction(2, 3), Fraction(3, 4)]
    checks = 0
    for n in range(1, 6):
        samples = list(combinations_with_replacement(range(5), n))
        for a, b in product(samples, repeat=2):
            curve = margins(a, b)
            assert (min(curve) >= 0) == wins_at_all_thresholds(a, b)
            assert curve == margins(a[::-1], b)
            assert curve == [-v for v in margins(b, a)]
            checks += 1
    print("Verified", checks, "pairs of integer loss samples")
