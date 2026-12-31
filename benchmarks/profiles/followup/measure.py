"""Repeat the clone and Pike measurements with the recorded x86-64 binaries."""
from collections import Counter
import csv
import itertools
import os
from pathlib import Path
import random
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "swap"))
from swap import ARGS, EVENTS, OUTPUT, digest, measure

TAG_LOAD = {"all-fixes": 0x302BEB, "wide": 0x302C5F}


def counters(work, name, env):
    values, output = measure(work, ["./" + name, *ARGS], 2, env)
    if digest(output) != OUTPUT:
        raise ValueError(f"Unexpected output for {name}")
    return values


def samples(work, name, env, misses_only):
    period = 1013 if misses_only else 1009
    events = ["-e", f"cpu_core/mem_load_retired.l1_miss,period={period}/upp"]
    if misses_only:
        events.insert(0, "-d")
    else:
        events += ["-e", "cpu_core/mem_load_retired.l1_hit,period=230003/upp"]
    with TemporaryDirectory(dir=work) as temp:
        path = Path(temp) / "cache.perf"
        cmd = ["taskset", "-c", "2", "perf", "record", "-q", "--no-buildid", "-o", path,
               *events, "--", "./" + name, *ARGS]
        output = subprocess.check_output(cmd, cwd=work, env=env)
        if digest(output) != OUTPUT:
            raise ValueError(f"Unexpected output for {name}")
        raw = path.read_bytes()
        assert raw[:8] == b"PERFILE2"
        pos, length = struct.unpack_from("<QQ", raw, 40)
        end = pos + length
        records = Counter()
        while pos < end:
            kind, _, size = struct.unpack_from("<IHH", raw, pos)
            assert size >= 8
            records[kind] += 1
            pos += size
        # Reject lost samples, throttling and truncated records.
        assert pos == end and not any(records[k] for k in (2, 5, 6, 13)), records
        script = subprocess.check_output(
            ["perf", "script", "-i", path, "-F", "comm,event,period,ip,dso,dsoff"],
            env=env, text=True)
    count = Counter()
    for line in script.splitlines():
        if not line.strip():
            continue
        task, interval, event, _, dso = line.split(maxsplit=4)
        assert task == name
        kind = "miss" if "l1_miss" in event else "hit"
        assert int(interval) == (period if kind == "miss" else 230003)
        count[kind] += 1
        # perf reports file offsets. These binaries map .text 0x1000 bytes higher.
        if dso == f"({work / name}+{TAG_LOAD[name] - 0x1000:#x})":
            count[kind + "_tag"] += 1
    assert records[9] == count["hit"] + count["miss"] and count["miss"] > 0
    if misses_only:
        return [count["miss"], count["miss_tag"]]
    assert count["hit_tag"] > 0
    return [count["hit"], count["miss"], count["hit_tag"], count["miss_tag"]]


def run(work, test):
    env = dict(LC_ALL="C", PATH=os.environ["PATH"], HOME=str(work), BGREP_NO_CACHE="1")
    if test == "clone":
        names = ["original", "one-fix", "all-fixes"]
        fields = EVENTS
        record = counters
    else:
        names = list(TAG_LOAD)
        fields = (["L1_miss_samples", "tag_miss_samples"] if test == "miss-only" else
                  ["L1_hit_samples", "L1_miss_samples", "tag_hit_samples", "tag_miss_samples"])

        def record(directory, name, environment):
            return samples(directory, name, environment, test == "miss-only")

    for line in (HERE / "hashes.txt").read_text().splitlines():
        expected, filename = line.split()
        if filename in [*names, "log50m.txt"] and digest((work / filename).read_bytes()) != expected:
            raise ValueError(f"Wrong build or log: {filename}")
    orders = list(itertools.permutations(names)) * (3 if test == "clone" else 5)
    random.Random(521 if test == "miss-only" else 319).shuffle(orders)
    with (work / f"{test}.csv").open("x", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["round", "slot", "variant", *fields])
        for name in names:
            record(work, name, env)
        for i, order in enumerate(orders, 1):
            for slot, name in enumerate(order, 1):
                writer.writerow([i, slot, name, *record(work, name, env)])
            f.flush()
    print(f"{test}: verified {len(names) * len(orders)} measured outputs")


if __name__ == "__main__":
    os.sched_setaffinity(0, {16})
    for test in ("clone", "cache", "miss-only"):
        run(Path(sys.argv[1]).resolve(), test)
