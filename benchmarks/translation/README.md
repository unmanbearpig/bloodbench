# Translation benchmark · 30 December 2026

Blood 0.0.19, ripgrep 16.0.0 and the Rust translation before and after commit `d9c3900`, on 24 workloads. All six programs produced identical output on every workload (directory output compared after sorting lines).

CPU time relative to Blood, geometric mean over all workloads: AVX2 build 3.76 before and 1.09 after, safe build 5.77 before and 2.71 after, ripgrep 1.32.

- `rust-*` is the source at `c36986d`, built for baseline x86-64. `new-*` is `d9c3900`, built for x86-64-v3 with `make both`. The Blood binary also targets x86-64-v3, so only `new-*` compares equal CPU levels.
- `d9c3900` replaced copies with borrows and moves where Blood does, stopped clearing read buffers, and gave the `unsafe` build one AVX2 instruction per lane operation.
- The safe build is slower than before on `rare literal -n`, `-C2` context, `-i`, PCRE and 8-word workloads, by up to 31% in CPU time.
- `replace -r` remains 2.7 times Blood's CPU time in both builds. Its cause has not been investigated.

[summary.csv](summary.csv) has median CPU time, quartiles, the median paired ratio to Blood with a bootstrap 95% interval, wall time and user-mode counters. [full.json](full.json) has every run as [wall ms, CPU ms]. [results.html](results.html) is the chart, styled for T3 Code. The first run, before the changes, is at `7e5cfab`.

- Ten rounds in shuffled order, after one warmup per program. Counters are medians of three separate `perf stat` runs.
- Intel Core Ultra 5 135H. Single-thread runs used CPU 17, a 2.5 GHz low-power core. Other programs used it intermittently during this run. `-j4` used cores shared with background jobs.
- A dozen nice-19 jobs ran on the other cores, including the core reading the output pipe. Use CPU time for comparisons. Wall time is disturbed.
- Inputs: the 50 MB log from `tools/log.py`, random-word text (80,000 lines, or 10,000 for the 400-word patterns), Blood's `src/compiler` and the generated 10,000-file tree.
- The scripts are a record of the procedure. Their executable and input paths point at the session's private directory and need editing to run again.
