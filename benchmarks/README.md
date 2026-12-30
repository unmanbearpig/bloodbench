# Local bgrep benchmark · 29 December 2026

These measurements used the earlier partial port at `02c9516`. The current translation is timed in [translation](translation/README.md).

The local compute queue was paused for measurements. All 12 worker processes were stopped, then resumed with the same job ID, start count and attempt. Other machines were left running. Programs outside the queue remained active. The laptop was thermally busy, so these are **quiet-core measurements on a loaded host**.

## Results

The original 50 MB regex printed 28,166 lines (2,835,982 bytes) in every run. On the primary run the median times were 40.62 ms for Blood, 79.82 ms for ripgrep 16, 80.89 ms for ripgrep 14, 100.48 ms for Rust AVX2 and 104.98 ms for safe Rust. The paired safe/AVX2 time ratio was 1.059 (descriptive 95% interval 1.056–1.072). Blood was 2.47× as fast as Rust AVX2 by the ratio of medians.

| Headline, medians of 3 separate user-mode counter runs | Instructions | Cycles | Branch misses |
|---|---:|---:|---:|
| Blood 0.0.19 | 169.7 M | 61.2 M | 175 k |
| Rust safe | 238.1 M | 109.8 M | 471 k |
| Rust AVX2 | 210.9 M | 101.1 M | 190 k |
| ripgrep 14.1.0 | 260.7 M | 148.2 M | 618 k |
| ripgrep 16.0.0 | 283.6 M | 146.6 M | 605 k |

The Rust feature reduces retired instructions by about 11.4% and branch misses by about 60%. It changes only the pair scanner. Both builds read a regular file into a Vec. The comparison with Blood includes differences in I/O, allocation and regex execution.

## I/O check

The second session used CPU 16, with CPU 17 reading stdout. Twelve rounds alternated the original file and an identical Linux memfd in RAM. All outputs were verified. These timings are independent of the primary session.

| Regex | Regular file ms | RAM ms | Regular file user ms | System ms | Minor faults |
|---|---:|---:|---:|---:|---:|
| Safe | 121.40 | 116.21 | 57.52 | 55.21 | 13,308 |
| AVX2 | 117.45 | 118.43 | 54.00 | 57.21 | 13,304.5 |
| Blood | 47.81 | 50.13 | 33.19 | 11.18 | 1,094 |
| rg 14 | 92.73 | 88.02 | 74.64 | 11.43 | 1,157 |
| rg 16 | 90.35 | 90.18 | 72.18 | 13.47 | 1,163 |

The very similar RAM timings argue against storage latency explaining the gap. The Rust port incurs about 12,210 extra minor faults compared with Blood. The 50,347,177-byte input spans 12,292 4 KiB pages. That is consistent with first-touch costs for the Rust input buffer. These measurements do not isolate how much of the system time each operation caused.

## Scope and noise

Intel Core Ultra 5 135H, Linux x86-64, Rust port 80dda96. Before pausing, nearly all 18 logical CPUs were busy. No performance core had a quiet sibling. Across the two final five- and eight-second checks CPU 17 averaged 0.64% busy. Single-thread runs were pinned there, with the pipe reader on CPU 16. These are 2.5 GHz low-power efficiency cores. Four-worker tree runs used logical CPUs 11, 10, 13 and 14, with separate physical cores. CPU package readings around the runs were 98–101°C. The high load makes the absolute times unsuitable for comparing against earlier P-core runs.

The estimated share of other CPU activity during the headline was 0.7% on CPU 17. For the source and four-worker tree cases it was roughly 36% and 19% respectively. These estimates subtract measured child CPU time from the busy ticks of the assigned cores, including gaps between timed launches. Source results were unstable. The second run gave 55.34 ms Blood, 69.77 ms AVX2, 92.83 ms safe, 79.11 ms rg 16 and 87.29 ms rg 14, reversing the first run's AVX2 versus Blood order. Treat the source and four-worker comparisons as exploratory.

## Files and procedure

- [results.html](results.html) selects any of the seven workloads. [summary.csv](summary.csv) reports wall and CPU medians in milliseconds, quartiles and paired safe/arm ratios. Values over 1 mean that arm took less time than safe Rust. The interval uses 5,000 bootstrap draws of ten blocks of two rounds in reversed order.
- [quiet.json](quiet.json) records commands, digests, core use, counter samples and every round in launch order. Each array is elapsed and child CPU milliseconds. [io.json](io.json) records elapsed, user CPU and system CPU milliseconds followed by minor page faults.
- Each primary workload ran three warmups per binary and 20 measured invocations per binary. Randomized rotations and their reversals gave every binary four turns at each launch position. All stdout went through a pipe. The timer includes process creation, output and exit. Verification ran outside the timer on every invocation. Directory output was sorted for hashing.
- [quiet.py](quiet.py) is specific to this Linux machine's CPU topology and thermal sensor. Its working directory contained the [Blood release source](https://github.com/anomalyco/blood/tree/2d107f137191b2c89b36998034017627a48fbf34) under `src`, a release `bgrep` built from that version with Clang 22 and BLOOD_CPU=x86-64-v3, Ubuntu Noble ripgrep 14.1.0 as `rg14`, and `corpus/log50m.txt` from [the generator](../tools/log.py). The two binaries in this project's release directory were built with make both. The local /usr/bin/rg provided ripgrep 16.
- Run the script with `prepare` in that directory to generate the tree and verify all programs. The normal invocation records the primary data. [io_check.py](io_check.py) records the follow-up. The scripts leave queue control to the caller. Copy both JSON outputs here and run [summarize.py](summarize.py) and [chart.py](chart.py) to regenerate the summaries.
