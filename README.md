# bloodbench

Rust translation of the bgrep search tool from [Blood v0.0.19](https://github.com/anomalyco/blood/tree/2d107f137191b2c89b36998034017627a48fbf34), pinned at `2d107f137191b2c89b36998034017627a48fbf34`. The command reports upstream bgrep version 0.1.9.

On a 50 MB log search, Blood used 48.31 ms of CPU time, the Rust AVX2 port used 48.19 ms and ripgrep 16 used 95.41 ms. All three printed the same 28,166 lines. Across [24 searches](benchmarks/translation/README.md), the AVX2 port used 1.03× as much CPU time as Blood, the safe build 2.56× and ripgrep 1.32×.

- [Run the benchmarks](benchmarks/translation/README.md#reproduce-the-comparison) or inspect the [summary](benchmarks/translation/summary.csv) and [individual runs](benchmarks/translation/full.json).
- [Inspect the cycle profiles](benchmarks/profiles/README.md) for the log search and capture replacement.

GPT-6.3 Astra in Codex translated the three packages and their tests. Claude Opus 5.6 then optimized the Rust code, including the AVX2 operations and the handling of borrowed data.

| Upstream | Rust | Translated tests |
| --- | --- | ---: |
| apps/bgrep | [bgrep/src](bgrep/src) | 430 |
| pkg/regex | [regex/src](regex/src) | 396 |
| pkg/walk | [walk/src](walk/src) | 113 |

The three crates contain the translated search planner, matchers, PCRE interpreter, Unicode tables, glob and ignore logic, traversal, parallel scheduling and output code. Each source file points back to its Blood path. The source line number in each test name identifies the original test. [source.json](source.json) records file hashes, declarations and test names.

## Build and check

Use stable Rust on x86-64 Linux with a C toolchain, Make, Python 3, Bubblewrap and common Unix tools including gzip, bzip2 and xz.

```sh
make both
target/release/bgrep-safe -n 'pub fn' bgrep/src
target/release/bgrep-unsafe -j1 -c 'pub fn' bgrep/src/main.rs
make check
make test
make benchmark
```

`make both` targets x86-64-v3 CPUs (AVX2, 2013 or later), the level used for the Blood reference build. Use `make both CPU=x86-64` for binaries that run on any 64-bit x86 machine.

`make test` runs each package serially in both configurations, and the `unsafe` one a second time at that CPU level to cover its AVX2 lane operations. Bubblewrap gives filesystem tests a private temporary directory and a read-only host filesystem. Some tests create FIFOs, run child processes, redirect descriptors, or measure process-wide allocation counts. Use this runner for the complete suite. `make benchmark` verifies the 50 MB workload's output and match count. Timings of this translation are in [benchmarks/translation](benchmarks/translation). The other data in [benchmarks](benchmarks) belongs to the older implementation at `02c9516`.

With a checkout of the pinned Blood source, also run

```sh
python3 tools/check-translation.py /path/to/blood
python3 tools/verify-tree.py /path/to/blood
```

## Translation boundaries

The translation follows upstream modules, functions, algorithms and tests. Rust ownership, error propagation, traits and the runtime adapters differ. [tools/port](tools/port) contains the initial parser and translation tools. The checked-in Rust includes hand corrections after generation.

* The default build forbids unsafe Rust in workspace code. External dependencies can use unsafe internally. Read-only maps use an owned buffer filled with positional reads. The `unsafe` feature uses file-backed mappings and AVX2 instructions. Mask and shuffle operations check the CPU at run time. The other lane operations use AVX2 only when the build targets it. Keep mapped files unchanged throughout a search. Both configurations use the same bgrep code.
* Rust support modules provide the Blood standard library operations used by these packages, including file descriptors, threads, fixed-width lanes, argument metadata, JSON, compression and process handling. The gzip and Zstandard adapters use flate2 and zstd. The regular expression and traversal engines come from the translated packages.
* The test runtime implements the model exploration, liveness, mutation and refinement checks used by the two parallel models. Seeded properties use a Rust trial runner. Blood's full shrinking and replay machinery is outside these packages.
* In `finish_stream_binary`, explicit context searches with a late NUL and no earlier hit continue checking for a match before reporting a binary notice. The pinned source stops at the NUL in this branch. The translated assertions at `binary_tests.blood` lines 1002 and 1159 require the notice for matches after it.
* The OS adapters target Linux. Windows and macOS code paths are covered only where the tests supply simulated inputs.

See [LICENSE-Blood](LICENSE-Blood) and [UNICODE-LICENSE.txt](UNICODE-LICENSE.txt).
