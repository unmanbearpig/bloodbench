"""Collect separate PEBS profiles for the real replacement command on CPU 2."""
from collections import Counter
import csv
import itertools
import os
from pathlib import Path
import random
import re
import struct
import subprocess
import sys
import tempfile

from swap import ARGS, LOG, OUTPUT, VARIANTS, digest, variants

# ELF virtual addresses in the block; every variant preserves the boundaries.
IPS = (0x36d1b7, 0x36d1bd, 0x36d1c3, 0x36d1c9, 0x36d1ce, 0x36d1d4, 0x36d1da,
       0x36d1e0, 0x36d1e5, 0x36d1eb, 0x36d1f1, 0x36d1f4, 0x36d1f8)
PERIOD = 191021


def record(work, name, env):
    path = work / "samples.perf"
    cmd = ["taskset", "-c", "2", "perf", "record", "-q", "--no-buildid", "-o", path,
           "-e", "cpu_core/cycles/upp", "-c", str(PERIOD), "--", "./" + name, *ARGS]
    data = subprocess.check_output(cmd, cwd=work, env=env)
    if digest(data) != OUTPUT:
        raise ValueError(f"Unexpected output for {name}")
    raw = path.read_bytes()
    assert raw[:8] == b"PERFILE2"
    pos, length = struct.unpack_from("<QQ", raw, 40)
    stop = pos + length
    records = Counter()
    while pos < stop:
        kind, _, size = struct.unpack_from("<IHH", raw, pos)
        assert size >= 8
        records[kind] += 1
        pos += size
    # PERF_RECORD_LOST, THROTTLE, UNTHROTTLE, LOST_SAMPLES
    assert pos == stop and not any(records[k] for k in (2, 5, 6, 13)), records
    script = subprocess.check_output(["perf", "script", "-i", path, "-F", "comm,ip,dso,dsoff"],
                                     text=True, env=env)
    path.unlink()
    hits = Counter()
    total = 0
    for line in script.splitlines():
        if not line.strip() or line.split()[0] != name:
            continue
        total += 1
        m = re.search(r'\((/.*)\+0x([a-f0-9]+)\)', line)
        if m and m[1] == str(work / name):
            hits[int(m[2], 16) + 0x1000] += 1
    assert total == records[9] and total > 1000, (total, records)
    assert not set(a for a in hits if IPS[0] <= a < 0x36d1fa).difference(IPS)
    return [total, *(hits[a] for a in IPS)]


def run(work, binary, log, result, repeats):
    env = dict(LC_ALL="C", PATH=os.environ["PATH"], HOME=str(work), BGREP_NO_CACHE="1")
    assert digest(log.read_bytes()) == LOG
    (work / "log50m.txt").symlink_to(log.resolve())
    for name, data in variants(binary).items():
        (work / name).write_bytes(data)
        (work / name).chmod(0o700)
    orders = list(itertools.permutations(VARIANTS)) * repeats
    random.Random(319).shuffle(orders)
    with result.open("x", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["round", "slot", "variant", "samples", *map(hex, IPS)])
        for i, order in enumerate(orders, 1):
            for slot, name in enumerate(order, 1):
                counts = record(work, name, env)
                writer.writerow([i, slot, name, *counts])
            f.flush()
    print(f"Verified {len(orders) * 3} replacement profiles")


if __name__ == "__main__":
    os.sched_setaffinity(0, {16})
    with tempfile.TemporaryDirectory() as temp:
        run(Path(temp), *map(Path, sys.argv[1:4]), int(sys.argv[4]))
