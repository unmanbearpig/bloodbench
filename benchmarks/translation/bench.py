"""Reproduce the 24 bgrep workloads on x86-64 Linux."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import random
import shutil
import statistics
import string
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RELEASE = ROOT / "target/release"
RNG = random.Random(3)
WORDS = ["".join(RNG.choice(string.ascii_lowercase) for _ in range(RNG.randrange(3, 9)))
         for _ in range(3000)]


def alternatives(n):
    return "|".join(WORDS[:n])


log = 'corpus/log50m.txt'
w10 = 'corpus/words10k.txt'
w80 = 'corpus/words80k.txt'
CASES = {
    'log: regex': ['-j1', 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}', log],
    'log: regex -c': ['-j1', '-c', 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}', log],
    'log: literal then regex': ['-j1', 'ERROR.*ms=[89][0-9]{2}', log],
    'log: literal': ['-j1', 'ERROR', log],
    'log: rare literal -n': ['-j1', '-n', 'NEEDLE_A', log],
    'log: literal -i': ['-j1', '-i', 'needle_a', log],
    'log: no match': ['-j1', 'ZZZ_absent', log],
    'log: \\w regex': ['-j1', '-c', 'trace=\\w+ msg=mu', log],
    'log: context -C2': ['-j1', '-n', '-C2', 'NEEDLE_A', log],
    'log: invert -v -c': ['-j1', '-v', '-c', 'INFO', log],
    'log: 4 levels -c': ['-j1', '-c', 'ERROR|WARN|DEBUG|FATAL', log],
    'log: replace -r': ['-j1', '-r', '<$1>', 'level=(\\w+) svc=svc-0', log],
    'log: PCRE lookahead': ['-j1', '-P', '-c', 'ERROR(?=.*ms=8)', log],
    'words: 8 alts -o': ['-j1', '-o', alternatives(8), w80],
    'words: 8 alts -w': ['-j1', '-w', '-n', alternatives(8), w80],
    'words: 60 alts -c': ['-j1', '-c', alternatives(60), w80],
    'words: 60 alts -o': ['-j1', '-o', alternatives(60), w80],
    'words: 60 alts + regex -o': ['-j1', '-o', '(?:' + alternatives(60) + ')[a-z]', w80],
    'words10k: 400 alts -c': ['-j1', '-c', alternatives(400), w10],
    'words10k: 400 alts -o': ['-j1', '-o', alternatives(400), w10],
    'words10k: 400 alts -w': ['-j1', '-w', '-c', alternatives(400), w10],
    'tree: source -n': ['-j1', '-n', 'pub fn', 'src/compiler'],
    'tree: 10k files -j1': ['-j1', '-c', 'NEEDLE_A', 'corpus/tree'],
    'tree: 10k files -j4': ['-j4', '-c', 'NEEDLE_A', 'corpus/tree'],
}


def setup(source):
    Path("src").symlink_to(source, target_is_directory=True)
    Path("corpus").mkdir()
    subprocess.run([sys.executable, ROOT / "tools/log.py", log], check=True)
    with open(w80, "w") as large, open(w10, "w") as small:
        for i in range(80_000):
            line = " ".join(RNG.choice(WORDS) for _ in range(9)) + "\n"
            large.write(line)
            if i < 10_000:
                small.write(line)
    exts = ["log"] * 4 + ["txt"] * 3 + ["blood"] * 2 + ["json"]
    for i in range(10_000):
        directory = Path(f"corpus/tree/d{i // 100:02}")
        directory.mkdir(parents=True, exist_ok=True)
        body = f"alpha beta gamma delta {i}\n" if i % 37 else f"alpha beta gamma\nNEEDLE_A file {i}\n"
        (directory / f"file_{i % 100:03}.{exts[i % 10]}").write_text(body)


def once(cmd, env, cores, reader, expected):
    os.sched_setaffinity(0, cores)
    start = time.perf_counter_ns()
    with subprocess.Popen(cmd, stdout=subprocess.PIPE, env=env) as child:
        os.sched_setaffinity(0, {reader})
        data = child.stdout.read()
        _, status, usage = os.wait4(child.pid, 0)
        wall = (time.perf_counter_ns() - start) / 1e6
        child.returncode = os.waitstatus_to_exitcode(status)
    if cmd[-1].startswith(("src/", "corpus/tree")):
        data = b"".join(sorted(data.splitlines(keepends=True)))
    digest = [hashlib.sha256(data).hexdigest()[:16], data.count(b"\n"), child.returncode]
    if digest != expected:
        raise ValueError(f"{cmd[0]} {cmd[-1]}: expected {expected}, got {digest}")
    cpu = (usage.ru_utime + usage.ru_stime) * 1000
    return [round(wall, 3), round(cpu, 3)]


def counters(cmd, env, cores, pmu, rounds):
    if not pmu:
        return []
    events = ",".join(f"{pmu}/{event}/u" for event in ("instructions", "cycles", "branch-misses"))
    os.sched_setaffinity(0, cores)
    result = []
    for _ in range(3 if rounds > 1 else 1):
        p = subprocess.run(["perf", "stat", "-x,", "-e", events, "--", *cmd],
                           stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, env=env, text=True)
        values = [line.split(",")[0] for line in p.stderr.splitlines() if f",{pmu}/" in line]
        if len(values) != 3 or not all(v.isdigit() for v in values):
            raise RuntimeError(f"Check --pmu and CPU selection or omit --pmu. {p.stderr}")
        result.append([int(v) for v in values])
    return result


def main():
    cpus = sorted(os.sched_getaffinity(0))
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True, help="Blood 0.0.19 checkout")
    parser.add_argument("--blood", type=Path, required=True, help="Blood bgrep binary")
    parser.add_argument("--rg", type=Path, default=shutil.which("rg"), help="ripgrep with PCRE2")
    parser.add_argument("--rounds", type=int, default=10)
    parser.add_argument("--output", type=Path, default=ROOT / "target/translation.json")
    parser.add_argument("--cpu", type=int, default=cpus[0])
    parser.add_argument("--reader", type=int, default=cpus[-1])
    parser.add_argument("--workers", default=",".join(map(str, cpus[:4])), help="CPUs for -j4")
    parser.add_argument("--pmu", help="collect perf counters, e.g. cpu_atom or cpu_core")
    args = parser.parse_args()
    workers = [int(c) for c in args.workers.split(",")]
    if not {args.cpu, args.reader, *workers}.issubset(cpus) or args.rounds < 1:
        parser.error("choose available CPUs and at least one round")
    if args.rg is None:
        parser.error("install ripgrep or specify --rg")
    exes = {"blood": args.blood.resolve(), "new-avx2": RELEASE / "bgrep-unsafe",
            "new-safe": RELEASE / "bgrep-safe", "ripgrep": args.rg.resolve()}
    for path in exes.values():
        if not path.is_file():
            parser.error(f"missing executable {path}")
    source = args.source.resolve()
    output = args.output.resolve()
    if output == HERE / "full.json":
        parser.error("choose a new path for the results")
    output.parent.mkdir(parents=True, exist_ok=True)
    reference = json.loads((HERE / "full.json").read_text())["runs"]
    results = dict(core=args.cpu, reader=args.reader, tree4=workers, rounds=args.rounds,
                   sha={k: hashlib.sha256(p.read_bytes()).hexdigest() for k, p in exes.items()}, runs={})
    rng = random.Random("full.json")
    with tempfile.TemporaryDirectory() as temp:
        os.chdir(temp)
        try:
            setup(source)
            env = dict(PATH=os.environ["PATH"], HOME=temp, LC_ALL="C", BGREP_NO_CACHE="1")
            for name, argv in CASES.items():
                cores = set(workers) if "-j4" in argv else {args.cpu}
                commands = {k: [p, "--no-config", *argv] for k, p in exes.items()}
                expected = reference[name]["digest"]["blood"]
                samples = {k: [] for k in exes}
                for cmd in commands.values():
                    once(cmd, env, cores, args.reader, expected)
                order = list(exes)
                for i in range(args.rounds):
                    rng.shuffle(order)
                    for k in order if i % 2 else reversed(order):
                        samples[k].append(once(commands[k], env, cores, args.reader, expected))
                events = {k: counters(cmd, env, cores, args.pmu, args.rounds)
                          for k, cmd in commands.items()}
                results["runs"][name] = dict(args=argv, digest={k: expected for k in exes},
                                             t=samples, ev=events)
                print(f"{name:27}", *(f"{k} {statistics.median(t[1] for t in times):.1f} ms"
                                      for k, times in samples.items()), flush=True)
        finally:
            os.chdir(ROOT)
    output.write_text(json.dumps(results) + "\n")
    print(f"Verified {len(CASES)} workloads. Results in {output}")


if __name__ == "__main__":
    main()
