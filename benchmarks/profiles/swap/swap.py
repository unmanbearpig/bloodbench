"""Controlled instruction-order test for the published Rust AVX2 bgrep."""
import argparse
import csv
import hashlib
import itertools
import os
from pathlib import Path
import random
import subprocess
import tempfile

RUST = "6eddb90066b9f96bf94e0e3b55cb24e46536cc87a753ff9c06f024a150a36b3b"
LOG = "5cd8bb327d8124c941add4ff761722957628528ea7ac02b142b62b2ff62663a4"
OUTPUT = "c339cd6b33bd9051ba6ab219df47efbb69b5b01a6342872984de266fb0a8484b"
ARGS = ["--no-config", "-j1", "-r", "<$1>", r"level=(\w+) svc=svc-0", "log50m.txt"]
EVENTS = ("cycles", "instructions", "ld_blocks.store_forward")
VARIANTS = ("original", "renamed", "reordered")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def variants(binary):
    # Only the exact profiled executable has been checked for register liveness.
    raw = binary.read_bytes()
    if digest(raw) != RUST:
        raise ValueError("Expected the Rust AVX2 binary recorded in cycles.json")
    # Three six-byte instructions in pike_exec. The ELF .text mapping adds 0x1000.
    start = 0x36D1CE - 0x1000
    store = bytes.fromhex("c4 c1 78 11 4e 40")  # vmovups [r14+0x40],xmm1
    load = bytes.fromhex("c4 c1 7c 10 4e 40")   # vmovups ymm1,[r14+0x40]
    perm = bytes.fromhex("c4 c3 75 06 0e 21")   # vperm2f128 ymm1,ymm1,[r14],0x21
    if raw[start:start+18] != store + load + perm:
        raise ValueError("Unexpected instruction sequence")
    # YMM3 is unused in pike_exec. The permutation takes the upper half of
    # the load and the lower half at [r14], ignoring the 16 bytes at +0x40.
    load3 = bytes.fromhex("c4 c1 7c 10 5e 40")
    perm3 = bytes.fromhex("c4 c3 65 06 0e 21")
    return {
        "original": raw,
        "renamed": raw[:start] + store + load3 + perm3 + raw[start+18:],
        "reordered": raw[:start] + load3 + store + perm3 + raw[start+18:],
    }


def measure(directory, cmd, cpu, env):
    events = "{" + ",".join(f"cpu_core/{e}/u" for e in EVENTS) + "}"
    p = subprocess.run(["taskset", "-c", str(cpu), "perf", "stat", "-x,", "-e", events,
                        "--", *cmd], cwd=directory, capture_output=True, env=env, check=True)
    rows = [line.split(",") for line in p.stderr.decode().splitlines() if ",cpu_core/" in line]
    if len(rows) != len(EVENTS) or any(float(row[4]) < 99.99 for row in rows):
        raise RuntimeError(p.stderr.decode())
    return [int(row[0]) for row in rows], p.stdout


def run(directory, args, writer):
    env = dict(LC_ALL="C", PATH=os.environ["PATH"], HOME=str(directory), BGREP_NO_CACHE="1")
    if digest(args.log.read_bytes()) != LOG:
        raise ValueError("Regenerate the 50 MB log with tools/log.py")
    (directory / "log50m.txt").symlink_to(args.log.resolve())
    images = variants(args.binary)
    expected = None
    for name, data in images.items():
        path = directory / name
        path.write_bytes(data)
        path.chmod(0o700)
        print(name, digest(data), flush=True)
        _, output = measure(directory, ["./" + name, *ARGS], args.cpu, env)
        if digest(output) != OUTPUT:
            raise ValueError(f"{name} warmup output differs")
        expected = output
    orders = list(itertools.permutations(VARIANTS)) * args.repeats
    random.Random(319).shuffle(orders)
    for i, order in enumerate(orders, 1):
        for slot, name in enumerate(order, 1):
            counts, output = measure(directory, ["./" + name, *ARGS], args.cpu, env)
            if output != expected:
                raise ValueError(f"{name} output differs in round {i}")
            writer.writerow([i, slot, name, *counts])
    print(f"Verified {3*len(orders)} measured outputs of {len(expected)} bytes each")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("log", type=Path)
    parser.add_argument("csv", type=Path)
    parser.add_argument("--cpu", type=int, default=2)
    parser.add_argument("--reader", type=int, default=16)
    parser.add_argument("--repeats", type=int, default=6, help="sets of six balanced triplets")
    args = parser.parse_args()
    os.sched_setaffinity(0, {args.reader})
    with tempfile.TemporaryDirectory() as temp, args.csv.open("x", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(["round", "slot", "variant", *EVENTS])
        run(Path(temp), args, writer)
