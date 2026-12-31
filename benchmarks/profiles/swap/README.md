# Does the store in the Rust buffer swap block the next load?

In the [first profile](../README.md), the Rust swap and exit check took an estimated 24.12 cycles per pass, compared with 17.45 in Blood. The 32-byte load at `0x36d1d4` accounted for over half the Rust block's samples. The preceding store wrote only the first 16 bytes of that load. Can the CPU supply the load directly from that store?

## Change the order in bgrep

[swap.py](swap.py) makes temporary copies of the profiled AVX2 executable. The shuffle at `0x36d1da` keeps the upper 16 bytes of the load and discards the 16 bytes the store changes. Reading first therefore gives the same result, provided the load leaves the store's source register intact. In the original, `xmm1` is the low half of `ymm1`.

* `original` runs the unmodified binary.
* `renamed` loads into the unused `ymm3` and reads it in the shuffle. This controls for changing registers.
* `reordered` exchanges just the two six-byte moves in `renamed`. All three versions have the same 13 instruction boundaries.

I ran the same replacement on the 50 MB log on performance core 2 of an Intel Core Ultra 5 135H under Linux. The pipe reader ran on CPU 16. Every invocation produced the same 13,561,067 bytes.

| Version | Estimated cycles per swap and exit check | Median blocked loads per command | Median user cycles per command |
|---|---:|---:|---:|
| Original | 21.17 | 14,501,590 | 1,910,648,104.5 |
| Renamed, store first | 21.23 | 14,546,756 | 1,911,199,362.5 |
| Renamed, load first | 18.48 | 14,537,890.5 | 1,974,010,425 |

[whole.csv](whole.csv) contains 36 rounds after warmup, with all six orders repeated six times and shuffled. I grouped user cycles, instructions and `cpu_core/ld_blocks.store_forward/u` in one `perf stat` run per command. This event counts loads blocked by overlapping stores that cannot forward their data. It covers the entire command and gives no duration or instruction address.

[samples.csv](samples.csv) contains 12 separate rounds of `perf record -e cpu_core/cycles/upp -c 191021`. Each row records total samples and hits at each of the 13 addresses. I multiplied each version's median cycles by the fraction of its pooled samples inside the block, then divided by the [6,284,376 passes](../cycles.json). Use the fresh controls here for comparisons. The earlier run used a different sampling period and had a different baseline.

The estimate for the block fell by 13% against the register control. The full command used more cycles in 25 of the 36 paired rounds. The median within-round change was +1.85% against the control (95% bootstrap interval +0.44% to +4.49%) and +2.59% against the original (−1.07% to +6.22%). These are medians of paired changes. Other work shared the machine.

## Isolate the overlap

[replay.S](replay.S) repeats the same 67 bytes, including the untaken exit branch, on a ring of 128 independent headers. [replay.py](replay.py) checks the bytes and alignment. The matcher clears two lengths at `0x36cf7d` and `0x36cf85` and can update them again at `0x36d148` and `0x36d16b`. Its wide loads span offsets `0x30–0x4f` and `0x40–0x5f`.

The replay puts two eight-byte writes immediately before the block, closer than in the real program. They target either the lengths at offsets `0x40` and `0x58` or unused padding at `0x60` and `0x68` on the same cache line. [replay.csv](replay.csv) covers all 24 orders once, with 16,777,216 passes per invocation.

| Earlier writes | Median blocked loads/pass, store first | Load first | Median loop cycles/pass, store first | Load first |
|---|---:|---:|---:|---:|
| Padding | 1.00141 | <0.00001 | 25.41 | 5.22 |
| Lengths | 1.99052 | 1.98523 | 42.19 | 23.64 |

The adjacent pair causes a blocked load in isolation. Earlier overlapping stores can hide that change in the event count. Loop cycles include the two extra writes and loop overhead. This test cannot assign the original Blood/Rust gap to the pair.

## Reproduce

Run from the repository root. Recomputing the tables needs only Python 3 and the checked-in CSV files.

```sh
s=benchmarks/profiles/swap
python3 -B "$s/analyze.py"
```

For new measurements, use Linux x86-64 with AVX2, GNU binutils, taskset, perf and permission to count the Intel core events above. The scripts use CPUs 2 and 16. Adjust the affinity for a different topology. The isolated loop runs independently of bgrep.

```sh
mkdir -p target/swap
python3 -B "$s/replay.py" target/swap/replay.csv
```

The full-command tests require the exact [profiled binary](../cycles.json) built with rustc 1.99.0 at `b926211`. The scripts check its SHA-256 before patching because addresses and register usage can change between builds. Use a fresh output directory for each run.

```sh
make both
python3 tools/log.py target/swap/log50m.txt
bin=target/release/bgrep-unsafe
python3 -B "$s/swap.py" "$bin" target/swap/log50m.txt target/swap/whole.csv
python3 -B "$s/sample.py" "$bin" target/swap/log50m.txt target/swap/samples.csv 2
python3 -B "$s/analyze.py" target/swap
```
