"""Recompute the article's tables from the saved counter and PEBS data."""
from collections import Counter, defaultdict
import csv
from itertools import permutations
from pathlib import Path
import random
from statistics import median
import sys

from swap import VARIANTS

PASSES = 6_284_376  # Callgrind count from ../cycles.json for this input
REPLAY_PASSES = 128 * 131072


def interval(values):
    # Bootstrap the paired median, keeping the values from each round together.
    rng = random.Random(20261231)
    draws = sorted(median(rng.choices(values, k=len(values))) for _ in range(20000))
    return median(values), draws[500], draws[19499]


def read_csv(path, arms):
    rounds = defaultdict(dict)
    with open(path) as f:
        for row in csv.DictReader(f):
            name = row.pop("variant")
            slot = int(row.pop("slot"))
            run = rounds[int(row.pop("round"))]
            assert name not in run and slot == len(run) + 1
            run[name] = {k: int(x) for k, x in row.items()}
    weights = Counter(tuple(r) for r in rounds.values())
    assert set(weights) == set(permutations(arms))
    assert len(set(weights.values())) == 1
    return list(rounds.values())


def report(directory):
    whole = read_csv(directory / "whole.csv", VARIANTS)
    samples = read_csv(directory / "samples.csv", VARIANTS)
    print("Variant, median cycles, median blocked loads, block samples, total samples, cycles/pass")
    for v in VARIANTS:
        cycles = median(r[v]["cycles"] for r in whole)
        blocked = median(r[v]["ld_blocks.store_forward"] for r in whole)
        hits = sum((Counter(r[v]) for r in samples), Counter())
        total = hits.pop("samples")
        block = sum(hits.values())
        print(v, cycles, blocked, block, total, round(cycles * block / (total * PASSES), 2))
    for base in ("original", "renamed"):
        changes = [100 * (r["reordered"]["cycles"] / r[base]["cycles"] - 1) for r in whole]
        print("Reordered vs", base, "paired median % change and 95% interval:",
              [round(x, 2) for x in interval(changes)])
        print("More cycles in", sum(x > 0 for x in changes), "of", len(whole), "rounds")
    arms = ["padding-renamed", "padding-reordered", "lengths-renamed", "lengths-reordered"]
    replay = read_csv(directory / "replay.csv", arms)
    print("Replay, median blocked loads per pass, median cycles per pass including loop overhead")
    for v in arms:
        print(v, *(round(median(r[v][key] for r in replay) / REPLAY_PASSES, 5)
                   for key in ("ld_blocks.store_forward", "cycles")))


if __name__ == "__main__":
    report(Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent)
