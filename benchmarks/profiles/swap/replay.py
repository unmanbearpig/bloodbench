"""Check for blocked loads with and without earlier writes into the headers."""
import csv
import itertools
import os
from pathlib import Path
import random
import statistics
import subprocess
import sys
import tempfile

from swap import EVENTS, digest, measure

PASSES = 128 * 131072
# SHA-256 of the exact 67 bytes at [0x36d1b7, 0x36d1fa) in each test binary.
BLOCKS = {
    "renamed": "7c475e50dbf556129bc5a8c4321a8233fe45d7c36d3296d127ffea6fd8237a14",
    "reordered": "8a2690a40bcc68236f4162a036a25b62c32f46ca98dc0e23cc9ad6c848dd4d9d",
}


def build(directory, assembly, name, early, reverse, expected):
    obj = directory / "replay.o"
    path = directory / name
    subprocess.run(["as", "--defsym", f"EARLY={early}", "--defsym", f"REVERSE={reverse}",
                    "-o", obj, assembly], check=True)
    subprocess.run(["ld", "-o", path, obj], check=True)
    # The complete swap including the conditional jump must be byte-identical.
    image = path.read_bytes()
    if not any(digest(image[i:i+67]) == expected for i in range(0x37, len(image), 64)):
        raise ValueError(f"{name}: check the assembler and block alignment")


def main(directory, output):
    env = dict(PATH=os.environ["PATH"], LC_ALL="C", HOME=str(directory))
    arms = {}
    for early, reverse in itertools.product((0, 1), repeat=2):
        order = "reordered" if reverse else "renamed"
        name = ("lengths" if early else "padding") + "-" + order
        build(directory, Path(__file__).with_name("replay.S"), name, early, reverse,
              BLOCKS[order])
        arms[name] = []
        measure(directory, ["./" + name], 2, env)
    orders = list(itertools.permutations(arms))
    random.Random(319).shuffle(orders)
    with output.open("x", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["round", "slot", "variant", *EVENTS])
        for i, order in enumerate(orders, 1):
            for slot, name in enumerate(order, 1):
                counts, _ = measure(directory, ["./" + name], 2, env)
                arms[name].append(counts)
                writer.writerow([i, slot, name, *counts])
    for name, rows in arms.items():
        print(name, [round(statistics.median(seq)/PASSES, 6) for seq in zip(*rows)])


if __name__ == "__main__":
    os.sched_setaffinity(0, {16})
    with tempfile.TemporaryDirectory() as temp:
        main(Path(temp), Path(sys.argv[1]))
