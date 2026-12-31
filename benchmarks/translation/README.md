# Translation benchmark · 30 December 2026

Blood 0.0.19, ripgrep 16.0.0 and the Rust translation at `b926211`, on 24 workloads. Blood and both Rust builds target x86-64-v3. All four programs produced identical output on every workload (directory output compared after sorting lines).

The table shows the geometric mean of the CPU time ratios to Blood across all 24 workloads.

| Program | At `c36986d` | At `d9c3900` | At `b926211` |
| --- | ---: | ---: | ---: |
| Rust, AVX2 (`unsafe`) | 3.76 | 1.09 | 1.03 |
| Rust, safe | 5.77 | 2.71 | 2.56 |
| ripgrep | 1.32 | 1.32 | 1.32 |

The first two columns come from one earlier run, recorded at `5e5b23a`, where `c36986d` was built for baseline x86-64.

- `d9c3900` gave the `unsafe` build one AVX2 instruction per lane operation, replaced copies with moves and stopped clearing read buffers.
- `b926211` borrows engines, sets, templates and records where the translation copied them, and lists directories from the open descriptor. The earlier code reopened each directory.
- In `replace -r`, about 10% of the AVX2 build's user cycles are in the system allocator.
- ripgrep uses a quarter of Blood's CPU time on `replace -r` and 0.41 of it on the 60-word regex. The translation follows Blood there.

[summary.csv](summary.csv) has median CPU time, quartiles, the median paired ratio to Blood with a bootstrap 95% interval, wall time and user-mode counters. [full.json](full.json) has every run as [wall ms, CPU ms]. [results.html](results.html) is a standalone chart. Download it and open it in a browser.

- Ten rounds in shuffled order, after one warmup per program. Counters are medians of three separate `perf stat` runs.
- Intel Core Ultra 5 135H. Single-thread runs used CPU 17, a 2.5 GHz low-power core, mostly idle otherwise. `-j4` used cores shared with background jobs.
- A dozen nice-19 jobs ran on the other cores, including the core reading the output pipe. Use CPU time for comparisons. Wall time is disturbed.
- Inputs: the 50 MB log from `tools/log.py`, random-word text (80,000 lines, or 10,000 for the 400-word patterns), Blood's `src/compiler` and the generated 10,000-file tree.

## Reproduce the comparison

Use x86-64-v3 Linux, the [Blood 0.0.19 compiler](https://github.com/anomalyco/blood/releases/tag/v0.0.19), Clang, stable Rust, Python 3 and ripgrep with PCRE2 support. The recorded run used Clang 22.1.8, rustc 1.99.0 and ripgrep 16.0.0. Run these commands from the root of this repository, with `blood` and `rg` on your PATH.

```sh
make both
git init target/blood-src
git -C target/blood-src fetch --depth=1 https://github.com/anomalyco/blood.git 2d107f137191b2c89b36998034017627a48fbf34
git -C target/blood-src checkout --detach FETCH_HEAD
(cd target/blood-src && BLOOD_CPU=x86-64-v3 BLOOD_CC=clang blood build --release bgrep.main -o ../bgrep-ref)
python3 benchmarks/translation/bench.py --source target/blood-src --blood target/bgrep-ref
python3 benchmarks/translation/report.py target/translation.json
python3 benchmarks/translation/chart.py target/rows-rerun.json
```

The runner regenerates the log, random words and file tree in a temporary directory. Every warmup and timed run must match the saved output digest, line count and exit status in [full.json](full.json). It sorts directory output before hashing. The reports go to `target/summary-rerun.csv` and `target/results-rerun.html`.

The default is ten timed rounds. Add `--rounds 1` for a quick check. To choose CPU affinity and collect hardware counters, the original machine used `--cpu 17 --reader 16 --workers 10,12,14,15 --pmu cpu_atom`. Choose CPUs and a perf event source supported by your machine. Without `--pmu`, the runner skips hardware counters.

To recompute the published summary without running the searches, copy [full.json](full.json) to `target/translation.json` and run the final two commands.
