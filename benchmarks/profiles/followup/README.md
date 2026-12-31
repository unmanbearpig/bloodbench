# Why the two bgreps differ

These experiments use the [same two commands](../README.md) on the generated 50 MB log. The headline CPU times, the original cycle profiles and each follow-up come from separate runs. Use the controls within each experiment.

## The two filters

[ripgrep14.json](ripgrep14.json) records the earlier reproduction with Blood 0.0.19 and ripgrep 14.1.0. Each timing pair lists bgrep then ripgrep, each as [elapsed ms, CPU ms]. The median elapsed times over ten rounds were 29.94 and 64.66 ms. The separate ripgrep profile put 71.74% of 8,022 samples in `find_fwd`. The GDB values show the initial pair in each program. The later [search-plan experiment](../search-plans.json) uses ripgrep 16.

Count the lines that would pass each test if applied to the entire log. bgrep actually changes filters as it scans.

```sh
python3 tools/log.py target/log50m.txt
for pattern in 'svc-' 'svc-[01]' 'svc-(0[0-9]|1[0-5])' 'ms=[89]' 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}'; do
    grep -Ec "$pattern" target/log50m.txt
done
```

The counts are 500,000, 312,867, 250,676, 56,233 and 28,166. The first 64 service-prefix hits end at byte 10,893. The next 35 latency hits take the cursor to byte 45,636, crossing the [32 KiB trial limit](https://github.com/anomalyco/blood/blob/2d107f137191b2c89b36998034017627a48fbf34/apps/bgrep/search/regex.blood#L514-L564).

## LLVM and the scan

[compiler.txt](compiler.txt) contains excerpts for all four compiled blocks. I captured optimized IR after `codegenprepare` and machine instructions after `finalize-isel` with `-filter-print-funcs=<symbol> -print-after=codegenprepare,finalize-isel` using Clang 22.1.8 and rustc 1.99.0 (LLVM 23.1.1). Pass each LLVM option through `-mllvm` in Clang or `-C llvm-args=` in rustc. The traced Rust binary matched the published SHA-256. The scans use the same 32-byte load width.

Blood's second bounds check splits the four loads between two basic blocks. In Rust, all four are together. LLVM's [instruction selector](https://github.com/llvm/llvm-project/blob/llvmorg-23.1.1/llvm/lib/CodeGen/SelectionDAG/ScheduleDAGSDNodes.cpp#L194-L306) can cluster nearby loads from one base in the same block. The x86 rule appears in both [LLVM 22](https://github.com/llvm/llvm-project/blob/llvmorg-22.1.8/llvm/lib/Target/X86/X86InstrInfo.cpp#L8844-L8981) and [LLVM 23](https://github.com/llvm/llvm-project/blob/llvmorg-23.1.1/llvm/lib/Target/X86/X86InstrInfo.cpp#L9109-L9153).

I moved the first two loads and their address calculations below the second guard in the optimized Blood IR, preserving both guards. Running `llc` 22.1.8 on each version changed the order from x0, y0, x1, y1 to x0, x1, y0, y1. See the last two blocks of [compiler.txt](compiler.txt). This tests code generation only. The standalone `llc` run can assign different registers from the profiled Clang build.

From the repository root, with the [pinned Blood source](../../translation/README.md#reproduce-the-comparison) in `target/blood-src` and the published toolchains on PATH, use Bash for the commands below.

```sh
f=$PWD/benchmarks/profiles/followup
mkdir -p target/ir-test
cd target/ir-test
(cd ../blood-src && BLOOD_CPU=x86-64-v3 BLOOD_CC=clang BLOOD_KEEP_SYMS=1 blood build --release --emit-ir bgrep.main -o ../ir-test/ir)
read -ra flags <<< "$(sed -n 's/^cflags: //p' ir/MANIFEST.txt)"
shard=$(grep -l '^define .*\.alt_next_pair2_exact\$' ir/*.ll)
clang "${flags[@]}" -S -emit-llvm "$shard" -o blood-opt.ll
python3 "$f/move-loads.py" blood-opt.ll > grouped.ll
for name in blood-opt grouped; do
    llc -O3 -mcpu=x86-64-v3 -relocation-model=pic -function-sections -filetype=obj "$name.ll" -o "$name.o"
    objdump -d -Mintel --no-show-raw-insn "$name.o" | sed -n '/<.*\.alt_next_pair2_exact\$[^>]*>:/,/^$/p'
done
```

As a second check I compiled [a synthetic pair matcher](cluster.rs) with two masks at three distances. At 32 and 512 bytes the same-base loads paired up. At 520 they separated. For each distance Clang 22 compiling rustc's already optimized IR emitted the same function bytes as rustc's LLVM 23. Run the following in `target/ir-test`.

```sh
rustc -O --edition=2021 -C target-cpu=x86-64-v3 --emit=obj,llvm-ir "$f/cluster.rs"
clang --target=x86_64-unknown-linux-gnu -march=x86-64-v3 -O3 -ffunction-sections -c -x ir -o clang22.o cluster.ll
for name in near edge far; do
    for file in cluster clang22; do
        objcopy -O binary --only-section=".text.$name" "$file.o" "$file.$name"
    done
    test -s "cluster.$name" && cmp "cluster.$name" "clang22.$name"
    objdump -d -Mintel --disassemble="$name" cluster.o
done
```

## DFA lookup

[Blood's entry test](https://github.com/anomalyco/blood/blob/2d107f137191b2c89b36998034017627a48fbf34/pkg/regex/match/scan.blood#L39-L44) requires a nonempty power-of-two table. The index is masked by length minus one. [dfa.txt](dfa.txt) traces the saved length at `[rbp-0x80]` and the mask at `[rbp-0x78]` to the extra zero check and branch to `__blood_trap_bounds`. Both instructions and the following table load ran 1,651,207 times. I did not time the check separately.

## Removing one clone

The [18 paired rounds](clone.csv) used all six orders three times each, shuffled after a warmup per version. All 54 measured replacements produced the same output. The single edit includes any changes it triggered in code generation.

| Rust build | Median user CPU cycles | Median user instructions |
|---|---:|---:|
| Original | 4,067,850,090.5 | 9,051,167,037.5 |
| One change | 1,996,301,073 | 7,144,638,747.5 |
| All changes | 1,913,497,215 | 7,034,187,539 |

In the first run the median cycle reduction was 51.42% (95% bootstrap interval 49.37–52.30%). The median share of savings was 95.48% (92.24–97.88%). For each round the share is (original − one change) / (original − all changes).

A [repeat](repeat/clone.csv) with rebuilt, hash-matched binaries gave a 50.84% cycle reduction and 97.44% share of savings. All 54 outputs matched again.

## Pike dispatch and buffer swap

The offsets of the tag, mask, flag and target for `PikeOp::Ahead` were 0, 8, 16, 20 in [Blood](pike.txt) and 0, 8, 1, 4 in [Rust](layout.rs). Adding `#[repr(C, u8)]` reproduced the 24-byte stride and Blood offsets in Rust. At the first dispatch GDB showed 21 entries in both Rust builds, occupying 336 or 504 bytes.

The opcode-tag loads were at `0x302beb` and `0x302c5f` respectively. The wider Rust build had more retired L1 miss samples there in 10/10 [paired profiles](cache.csv) with miss period 1,009 and hit period 230,003, then 8/10 [miss-only pairs](miss-only.csv) at period 1,013. A repeat gave 6/10 in [paired profiles](repeat/cache.csv) and 8/10 in [miss-only pairs](repeat/miss-only.csv). All outputs matched. These samples vary substantially. Changing the representation also changes generated code. This measures neither Blood cache behavior nor a whole-command speedup.

For the swap, the two optimized IR excerpts show six 24-byte copies in Blood and a vector shuffle in Rust. The [separate replay experiment](../swap/) isolates the overlapping store and load.

## Reproduce the counter measurements

From the repository root, `python3 -B benchmarks/profiles/followup/analyze.py` recomputes the paired estimates from the CSV files. Append `benchmarks/profiles/followup/repeat` for the second run. For a fresh run use Linux, the same Intel Core Ultra 5 135H events, `taskset` and `perf`. The scripts pin the command to CPU 2 and its reader to CPU 16.

Build the following versions in separate source and target directories with `RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release --locked --features unsafe` using rustc 1.99.0. Copy each `target/release/bgrep` to a fresh directory under the name shown.

* `original` is `d9c3900`.
* `one-fix` is `d9c3900` with only line 36 in `bgrep/src/output/body.rs` changed from `((*e).clone())` to `(&*e)`.
* `all-fixes` is `b926211`.
* `wide` is `b926211` with `#[repr(C, u8)]` immediately above `pub enum PikeOp` in `regex/src/pike.rs`.

For the layout probe run `rustc --edition=2021 --extern direct_regex=target/release/libdirect_regex.rlib -L dependency=target/release/deps /path/to/layout.rs -o target/layout && target/layout` in each of the last two builds.

Generate `log50m.txt` there with `tools/log.py`. From the repository root run `python3 -B benchmarks/profiles/followup/measure.py DIRECTORY` and `python3 -B benchmarks/profiles/followup/analyze.py DIRECTORY`. The counter runner checks the hashes in [hashes.txt](hashes.txt) because the sample addresses depend on these exact builds. It creates new CSVs and refuses to overwrite saved results.
