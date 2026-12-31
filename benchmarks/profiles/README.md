# Where bgrep spent its cycles

The two commands use the same 50 MB log as the [24-workload comparison](../translation/README.md). The profiles used performance core 2 on an Intel Core Ultra 5 135H. The original timing comparison used a low-power core.

```sh
python3 tools/log.py log50m.txt
export BGREP_NO_CACHE=1 LC_ALL=C
bgrep --no-config -j1 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}' log50m.txt
bgrep --no-config -j1 -r '<$1>' 'level=(\w+) svc=svc-0' log50m.txt
```

## Cycles per pass

A pass starts at the first instruction in the excerpt. These are estimated user cycles, excluding work in called functions. The two versions entered each block the same number of times.

| Command | Block | Passes | Blood | Rust AVX2 |
| --- | --- | ---: | ---: | ---: |
| Search | [Scan 64 positions](../../bgrep/src/alt/scan.rs#L627-L629) | 744,031 | 18.55 | 17.53 |
| Search | [Check a candidate](../../regex/src/match/scan.rs#L441-L447) | 1,651,207 | 4.54 | 3.49 |
| Replace | [Set up captures](../../bgrep/src/output/body.rs#L34-L39) | 156,334 | 5.52 | 3.73 |
| Replace | [Dispatch a regex instruction](../../regex/src/pike/vm.rs#L221-L223) | 17,039,152 | 3.33 | 3.51 |
| Replace | [Swap buffers and test for exit](../../regex/src/pike/vm.rs#L1756-L1760) | 6,284,376 | 17.45 | 24.12 |

[Instructions](instructions.csv) gives the assembly, execution count, sample count and cycle estimates at each address. The `clone` rows cover the [old Rust call site](https://github.com/unmanbearpig/bloodbench/blob/d9c390066aafb9db1ae304043f438582e729afa9/bgrep/src/output/body.rs#L34-L39). The call ran 156,334 times. The cost of copying the regex inside the call falls outside the excerpt.

[Profiles](cycles.json) contains the commands, revisions, executable and output hashes, individual counter runs, sample histograms and block totals. [Search plans](search-plans.json) compares the adaptive search with a control build in which `pick_alt_req_plan` returns no alternative.

[Buffer swap experiment](swap/) tests what happens when the 32-byte load moves ahead of the 16-byte store in Rust. It includes the full command, an isolated assembly loop and the raw counter data.

[Follow-up experiments](followup/) trace the LLVM load order, the bounds check and the Pike layout, and isolate the effect of borrowing the regex.

## Method

1. Count user cycles with `perf stat -e cpu_core/cycles/u`. After one warmup, alternate the two programs for 11 rounds. The earlier Rust binary ran separately for five rounds.
2. Sample user cycles with `perf record -e cpu_core/cycles/upp -c 51001`. The two current builds each ran 180 searches and 30 replacements. The old Rust build ran nine replacements. Compare stdout byte for byte.
3. Multiply median cycles per command by the fraction of samples at each address. The denominator includes libraries and unresolved samples. Sum the address estimates for a block before rounding.
4. Count executions in a separate run with `valgrind --tool=callgrind --dump-instr=yes --compress-pos=no`. Divide by the execution count for the per-execution estimate.

The CPU can execute several instructions at once. A sample can land on an instruction stalled by earlier work. Use the block totals when comparing implementations. Blank estimates in the CSV mean no samples. The execution column distinguishes instructions that ran from paths the input skipped.

Blood 0.0.19 was built with `BLOOD_KEEP_SYMS=1` for profiling. Its machine code matched the stripped build byte for byte. Rebuilding with another compiler can change the addresses. The Rust builds were [d9c3900](https://github.com/unmanbearpig/bloodbench/commit/d9c390066aafb9db1ae304043f438582e729afa9) and [b926211](https://github.com/unmanbearpig/bloodbench/commit/b926211f8c20af955a5f8bcb586f6fb2e84498fd).
