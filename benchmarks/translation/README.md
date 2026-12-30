# Translation benchmark · 29 December 2026

Blood 0.0.19, the Rust translation at `c36986d` (safe and AVX2 builds), the same two builds with [borrowing.patch](borrowing.patch), and ripgrep 16.0.0, on 23 workloads. All six programs produced identical output on every workload (directory output compared after sorting lines).

[summary.csv](summary.csv) has median CPU time, quartiles, the median paired ratio to Blood with a bootstrap 95% interval, wall time and user-mode counters. [full.json](full.json) has every run as [wall ms, CPU ms]. [results.html](results.html) is the chart, styled for T3 Code.

- `rust-*` is the committed code. `fixed-*` has borrowing.patch, which borrows the Teddy and Aho-Corasick matchers where the translation cloned them. The patch is not applied to the source tree.
- Ten rounds in shuffled order, after one warmup per program. Counters are medians of three separate `perf stat` runs.
- Intel Core Ultra 5 135H. Single-thread runs used CPU 17, a 2.5 GHz low-power core about 2.5% busy at the start. `-j4` used CPUs 8, 9, 10 and 12, which also ran background jobs.
- A dozen nice-19 jobs ran on the other cores, including the core reading the output pipe. Use CPU time for comparisons. Wall time is disturbed.
- Inputs: the 50 MB log from `tools/log.py`, random-word text (80,000 lines, or 10,000 for the 400-word patterns), Blood's `src/compiler` and the generated 10,000-file tree.
- The scripts are a record of the procedure. Their executable and input paths point at the session's private directory and need editing to run again.
