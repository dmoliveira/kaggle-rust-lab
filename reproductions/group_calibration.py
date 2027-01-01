"""Exact two-score calibration example for scikit-learn in Rust #1118."""
from collections import defaultdict
from math import isclose, log

# Four participants, each with forecasts 1/3 and 2/3.
rows = [(i, p, y) for i, pair in enumerate([(0, 0), (0, 1), (0, 1), (1, 1)])
        for p, y in zip([1/3, 2/3], pair)]


def logit(p):
    return log(p / (1 - p))


def check(data, factor):
    # Two distinct scores saturate a two-parameter logistic regression.
    # Fit the empirical rates exactly, then evaluate the group sandwich.
    low, high = sorted({p for _, p, _ in data})
    rates = {}
    for p in [low, high]:
        labels = [y for _, score, y in data if p == score]
        rates[p] = sum(labels) / len(labels)
    slope = (logit(rates[high]) - logit(rates[low])) / (logit(high) - logit(low))
    intercept = logit(rates[low]) - slope * logit(low)
    groups = defaultdict(lambda: [0., 0.])
    a = b = c = 0.
    for group, p, y in data:
        x, q = logit(p), rates[p]
        weight = q * (1 - q)
        a += weight
        b += weight * x
        c += weight * x * x
        groups[group][0] += y - q
        groups[group][1] += x * (y - q)
    det = a * c - b * b
    effects = [((c*u - b*v)/det, (a*v - b*u)/det) for u, v in groups.values()]
    covariance = [sum(e[i] * e[j] for e in effects) for i, j in [(0, 0), (0, 1), (1, 1)]]
    expected = [0., log(3)/log(2), factor*8/9, 0., factor*4/(9*log(2)**2)]
    actual = [intercept, slope, *covariance]
    for value, target in zip(actual, expected):
        assert isclose(value, target, abs_tol=1e-12, rel_tol=1e-12)
    print(len(groups), len(data), *(round(v, 6) for v in actual))


if __name__ == "__main__":
    check(rows, 1)
    check(rows[::-1] * 2, 1)
    check(rows + [(i+4, p, y) for i, p, y in rows], .5)
