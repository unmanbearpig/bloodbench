"""Recompute paired estimates from the saved replacement runs."""
from collections import Counter, defaultdict
import csv
from pathlib import Path
from random import Random
from statistics import median
import sys


def rounds(path, names, repetitions):
    by_round = defaultdict(dict)
    with path.open() as f:
        for row in csv.DictReader(f):
            group = by_round[row["round"]]
            assert int(row["slot"]) == len(group) + 1
            group[row["variant"]] = row
    orders = Counter(tuple(r) for r in by_round.values())
    assert all(set(r) == set(names) for r in orders)
    assert len(orders) == (6 if len(names) == 3 else 2)
    assert set(orders.values()) == {repetitions}
    return list(by_round.values())


def estimate(label, values):
    rng = Random(7826)
    draws = sorted(median(rng.choices(values, k=len(values))) for _ in range(20_000))
    print(f"{label}: {median(values):.2%} (95% bootstrap {draws[500]:.2%} to {draws[19499]:.2%})")


folder = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
builds = ("original", "one-fix", "all-fixes")
runs = rounds(folder / "clone.csv", builds, 3)
for name in builds:
    print(name, *(median(int(r[name][metric]) for r in runs) for metric in ("cycles", "instructions")))
cycles = [[int(r[name]["cycles"]) for name in builds] for r in runs]
estimate("Cycle reduction", [1 - one / old for old, one, final in cycles])
estimate("Share of savings", [(old - one) / (old - final) for old, one, final in cycles])

for filename in ("cache.csv", "miss-only.csv"):
    runs = rounds(folder / filename, ("all-fixes", "wide"), 5)
    higher = sum(int(r["wide"]["tag_miss_samples"]) > int(r["all-fixes"]["tag_miss_samples"])
                 for r in runs)
    print(f"{filename}: more tag miss samples for wide in {higher}/{len(runs)} pairs")
