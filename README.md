# bloodbench

Rust port of the search paths from [Blood 0.0.19](https://github.com/anomalyco/blood/tree/2d107f137191b2c89b36998034017627a48fbf34). The workspace builds a standalone `bgrep` and two Rust libraries. Running it requires neither Blood nor ripgrep.

## Build and run

Use stable Rust, a C toolchain, pkg-config, PCRE2, liblzma and make. The Rust bindings can also build bundled libraries on supported hosts. Tested on x86-64 Linux with Rust 1.99.0 and PCRE2 10.49.

```sh
make both
target/release/bgrep-safe -n 'pub fn' src
target/release/bgrep-unsafe -j1 -c 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}' log50m.txt
```

The default build is `cargo build --release --no-default-features`. To enable the AVX2 implementation use `cargo build --release --features unsafe`. Cargo writes both variants to the same `target/release/bgrep` path. `make both` preserves them under separate names. Check the build with `--version`.

* **Safe.** All three workspace crates forbid unsafe Rust in this configuration. The portable pair finder uses the safe memchr APIs and verifies byte pairs with slice indexing.
* **unsafe.** Only [the pair scanner](crates/blood-regex/src/scan.rs) opts in to explicit Rust intrinsics. It checks CPU support at runtime, compares two columns in groups of 32 using AVX2 on x86-64, then handles the tail with the portable path. Other CPUs use the portable implementation. Both versions use the same planner, match verification and output code.

The guarantee covers workspace code. Dependencies can use unsafe code, SIMD and FFI in either build. This includes the PCRE2 bindings and compression codecs. The switch compares two implementations of the same candidate search, so timing differences cannot be attributed solely to bounds checking.

## What was ported

* [blood-regex](crates/blood-regex/src/lib.rs) combines byte spans, ordered and longest search, captures and replacement with [a bounded ASCII position automaton](crates/blood-regex/src/compact.rs). It uses regex-syntax for parsing, regex and regex-automata for general verification and spans, and PCRE2 for the extended dialect. The compact table supports up to 128 consuming positions and 512 states. Unsupported expressions, non-ASCII paths and over-budget tables fall back to the general matcher.
* [The adaptive search planner](crates/blood-regex/src/prefilter.rs) extracts literal alternatives, scores byte pairs with Blood's frequency table, and switches after dense false positives. It can trial an interior required literal after 64 candidates. The planner only proposes lines. The matcher verifies them. State belongs to a scan, so parallel workers never share learned decisions.
* [blood-walk](crates/blood-walk/src/lib.rs) provides byte-oriented glob compilation, ordered include/exclude type selection, all 249 Blood file types, and ignore-aware traversal. It uses the ignore crate for directory enumeration, ignore files, and CLI glob overrides.
* [The CLI](src/main.rs) covers stdin, explicit paths, parallel recursive searches, Unicode and fixed patterns, counts, context, offsets, captures, multiline mode, JSON, binary detection, BOMs and compressed input. `--cache` enables a Rust-specific fragment index for eligible case-sensitive fixed searches under a single directory. Use `BGREP_CACHE_DIR` to override storage and `BGREP_NO_CACHE=1` to disable it.

## Verification

```sh
make test                     # Entire workspace, both configurations
make check                    # rustfmt and Clippy with warnings denied
make benchmark                # Rebuild, generate and verify the 50 MB search
python3 tools/verify-tree.py /path/to/blood-v0.0.19
```

The benchmark script accepts `PY` to override the Python interpreter. It validates the original 50,347,177-byte corpus hash, then checks the output digest, count and parity. The tree script uses the public compiler checkout and recreates the 10,000-file directory fixture. It sorts the output lines before hashing so parallel delivery order can vary.

Both release builds matched the earlier local Blood reference in these checks.

| Workload | Output lines | Output bytes |
| --- | ---: | ---: |
| 50 MB regex, one thread | 28,166 | 2,835,982 |
| Compiler source, numbered `pub fn` | 10,814 | 1,618,130 |
| Whole-tree `NEEDLE_A` counts, one and four threads | 271 | 8,536 |

The first test commit predates the implementation. [Fixture extraction](tools/fixtures.py) retains the original file and line identifiers. Run it with a clean Blood checkout at the commit above to regenerate [the data](tests/data). The Rust tests check 572 CLI and type cases, 755 regex cases and 323 glob cases. Additional Rust tests cover generated input, traversal, cache invalidation, raw paths, wide alternations, DFA agreement and SIMD boundaries. Three Rust tests are table drivers, so the number of test functions and the number of assertions differ.

## Scope and limits

This is a functional port of the benchmarked paths. There is no claim of full upstream parity. The extracted rows come from 181 of 939 upstream test declarations, with additional hand-translated cases. Assertions about private Blood layouts, allocator budgets, platform-specific syscalls and many other internal paths remain unported. The Rust libraries expose their own APIs. They do not reproduce every Blood compiler, splitter, PikeVM, or walk API.

The CLI currently collects directory paths before searching and buffers each input and its output. It lacks the original's streaming early exit, memory mapping, within-file worker striping and exact late-NUL semantics. Very large inputs may require substantial memory. Multiline context and replacement combinations, custom terminal styling, JSON timing details and uncommon dialect or platform behavior can differ. The Rust cache is independent of Blood's cache. Timing was not a pass criterion.

The upstream-derived fixtures, tables and algorithms are distributed under [Blood's MIT license](LICENSE-Blood).
