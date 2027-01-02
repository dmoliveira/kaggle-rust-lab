"""How batch composition changes an otherwise fixed classifier."""
from fractions import Fraction as F

# Two passages per true class. Scores are for class 1.
y = [0, 0, 1, 1]
p = [F(k, 10) for k in (1, 4, 6, 9)]

def report(ratio):
    w = [1, 1, ratio, ratio]
    mass = sum(a * b for a, b in zip(w, p)) / sum(w)
    # One column scaling step to equal class totals, then row normalization.
    q = [s * (1 - mass) / (s * (1 - mass) + (1 - s) * mass) for s in p]
    pred = [int(u > F(1, 2)) for u in q]
    recall = [F(sum(pred[i] == k for i in range(4) if y[i] == k), 2) for k in (0, 1)]
    # An explicit expanded population gives the same normalization.
    expanded = [s for s, count in zip(p, w) for _ in range(count)]
    assert mass == sum(expanded) / len(expanded)
    return mass, sum(recall) / 2, sum(a != b for a, b in zip(pred, y))

assert report(1) == (F(1, 2), 1, 0)
assert report(9) == (F(7, 10), F(3, 4), 1)

if __name__ == "__main__":
    print("Positive to negative ratio | Mean positive probability | Balanced accuracy | Flips")
    for ratio in (1, 9):
        mass, accuracy, flips = report(ratio)
        print(f"{ratio}:1 | {float(mass):.2f} | {float(accuracy):.2f} | {flips}")
