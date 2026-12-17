"""Rank binary splits by weighted Gini impurity; lower is better."""
from itertools import product
from math import isclose
import sys


def score(labels, feature):
    n = len(labels)
    if not n or len(feature) != n:
        raise ValueError("need equally sized, nonempty vectors")
    groups = [[y for y, x in zip(labels, feature) if x == b] for b in (0, 1)]
    return sum(2 * sum(g) * (len(g) - sum(g)) / len(g)
               for g in groups if g) / n


def oracle(labels, feature):
    # First select a random row; then draw two rows with replacement
    # from its leaf. Count the chance that their labels disagree.
    total = 0.0
    for b in feature:
        ys = [y for y, x in zip(labels, feature) if x == b]
        total += sum(a != c for a, c in product(ys, repeat=2)) / len(ys)**2
    return total / len(labels)


def main():
    if sys.argv[1:] == ["--test"]:
        count = 0
        for n in range(1, 7):
            for labels in product((0, 1), repeat=n):
                for feature in product((0, 1), repeat=n):
                    assert isclose(score(labels, feature), oracle(labels, feature),
                                   abs_tol=1e-12)
                    count += 1
        print(f"passed {count} comparisons")
        return
    labels = [0, 0, 1, 1, 1, 1]
    candidates = {"probe_a": [0, 0, 0, 1, 1, 1],
                  "probe_b": [0, 1, 0, 1, 0, 1]}
    for name in sorted(candidates, key=lambda k: (score(labels, candidates[k]), k)):
        print(f"{name} {score(labels, candidates[name]):.6f}")


if __name__ == "__main__":
    main()
