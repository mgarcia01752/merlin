# Reproducing the CPU study

[Results](report.md) · [Table schema](data/README.md) · [Design](design.md)

Use the project development environment on Linux x86-64. Native Linux hosts can use the same scripts. Record the actual processor, OS, virtualization, memory, resource limits, affinity, compiler and build profile with each experiment. Keep one study build active at a time. Keep Cargo caches. Use a fresh identifier and fresh output names on subsequent runs. Sample output files refuse replacement.

## Capture the engines

The [builder](../../../../tools/testing/fec_benchmark/cpu_build.py) exports only build inputs from a local commit or snapshots the working inputs. The optional probes are applied only inside that ignored tree. All baseline comparisons use the same harness. A missing anchor aborts instrumented builds. Check build receipts, lock hashes, extension SHA-256 and local edits before interpreting any results.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
D=docs/development/local/cpu-fec &&
B=tools/testing/fec_benchmark &&
P=local/qa/bin/python &&
F=docs/development/features/cpu-fec &&
mkdir -p "$D"
uname -a
lscpu
free -h
taskset -pc $$
cat /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max
local/rustup/toolchains/1.100.1-x86_64-unknown-linux-gnu/bin/rustc -vV
"$P" "$B/cpu_build.py" original_plain --revision d61ce9ce --plain
"$P" "$B/cpu_build.py" next_plain --plain
"$P" "$B/cpu_build.py" original_probe --revision d61ce9ce
"$P" "$B/cpu_build.py" next_probe
```

Use `--revision 48c4f30d` for the measured optimized source. Use 119e9118, 27b7c8bf, db432e97 or b07102f9 for intermediate candidates. Pin an available core with `taskset -c 2` before the interpreter for the final comparison protocol if CPU 2 is available. A pinned parent passes its affinity to the native child. Never pin a scaling run to a single core.

## Smoke, fast and extended

Routine CI already discovers the [framework tests](../../../../tools/testing/test_cpu_fec.py) in the tools/testing suite. These check pairing, sample count, adverse timing, survey mode and a deliberate scientific mismatch. Do not gate hosted CI on elapsed time. The optional native smoke uses one clean point per direction. The fast level adds active correction in both directions, 50-iteration exhaustion and mixed downstream 35/50 recovery. The [trial driver](../../../../tools/testing/fec_benchmark/cpu_trials.py) alternates engine order, records warm-ups with trial −1, and stops at any changed result or decision digest. Use both builds plain or both probed.

```bash
"$P" -m unittest discover -s tools/testing -p test_cpu_fec.py
"$P" "$B/cpu_trials.py" "$D/new-smoke.jsonl" original_probe next_probe --level smoke
"$P" "$B/cpu_trials.py" "$D/new-fast.jsonl" original_plain next_plain --level fast --warm --repeat 10
"$P" "$B/cpu_compare.py" "$D/new-fast.jsonl" "$D/new-fast.jsonl" original_plain next_plain "$D/new-fast.json"
```

The [comparator](../../../../tools/testing/fec_benchmark/cpu_compare.py) also accepts separate baseline and candidate JSONL files with identical points and trial IDs. Use paired alternating runs on one host for timing inference. The second form below only checks equality in a survey.

```bash
"$P" "$B/cpu_trials.py" "$D/new-survey.jsonl" original_probe next_probe --level extended --limits 50
"$P" "$B/cpu_compare.py" "$D/new-survey.jsonl" "$D/new-survey.jsonl" original_probe next_probe "$D/new-survey.json" --survey
"$P" "$B/cpu_trials.py" "$D/new-matrix.jsonl" original_probe next_probe --level extended --limits 5 10 20 30 50
```

The extended grid uses both spacings and all seven direction/loading combinations. Select specific dB points using `--db 24 23.5 23.25 22`, change the meaningful bit budget with `--bits`, or supply explicit cases. Each case takes direction, kHz, constellation size, dB, noise seed, meaningful bits and iteration cap. Add a case for each cap under comparison. The production default and the 50 reference coincide.

```bash
"$P" "$B/cpu_trials.py" "$D/new-primary.jsonl" original_plain next_plain --warm --repeat 10 \
  --case downstream 50 256 45 41 524288 50 --case downstream 50 256 24 41 56928 50 \
  --case downstream 25 64 18 197 28464 50 --case upstream 50 256 45 41 524288 50 \
  --case upstream 50 64 19 41 14232 50 --case upstream 50 256 24 41 14232 50 \
  --case upstream 50 64 18 41 14232 50
"$P" "$B/cpu_trials.py" "$D/new-recovery.jsonl" original_probe next_probe --warm --repeat 10 \
  --case downstream 25 64 18 197 28464 30 --case downstream 25 64 18 197 28464 50 \
  --case downstream 50 256 23.5 41 14232 10 --case downstream 50 256 23.5 41 14232 20 \
  --case upstream 50 64 18.5 41 14232 5 --case upstream 50 64 18.5 41 14232 10
for side in downstream upstream; do
  for bits in 8388608 83886080; do
    "$P" "$B/cpu_trials.py" "$D/new-$side-$bits.jsonl" original_plain next_plain \
      --case "$side" 50 256 45 41 "$bits" 50
  done
done
```

For the [single-point driver](../../../../tools/testing/fec_benchmark/cpu_point.py), set PYTHONPATH to an engine directory. A fresh process isolates memory, PRBS and RNG state. Its JSON object carries schema version, seven-element point, extension hash, result_id, observed counts, histogram, status, measured MER, configuration hash, CPU and wall ns, Linux peak KiB, rates and iteration statistics. Probe builds add stage ns, calls, nested matrix and toolbox times, family/length counts, pre and post errors and decision_id. Null means unavailable. Trial logs add engine_name and trial. The generic driver admits up to 100 MiB and 100 iterations subject to production execution limits. Use plain mode for sustained tests. A timeout or observer queue overflow is a failed measurement.

## Independent kernels and workers

Both ignored Rust tests run actual production kernels. The [operation runner](../../../../tools/testing/fec_benchmark/cpu_operations.py) accepts one or more release test executables. It saves raw ns grouped by family, operation and length or error count, plus decision signatures. Pass the original first and candidate last to obtain paired JSON summaries on stdout. To build an original test executable without changing the checkout, use a fresh ignored snapshot and add only the test adapters from the benchmark commit. The test modules in the initial benchmark commit predate production optimizations.

```bash
scripts/cargo-local.sh test --release --locked -p fec-codec --lib cpu_performance -- --ignored --nocapture
scripts/cargo-local.sh test --release --locked -p fec-codec --lib cpu_bch -- --ignored --nocapture
scripts/cargo-local.sh test --release --locked -p fec-codec --lib --no-run 2>"$D/current-executable.log"
exe=$(sed -n 's/^ *Executable .* (\(.*\))$/\1/p' "$D/current-executable.log")
"$P" "$B/cpu_operations.py" "$D/new-kernels.jsonl" "$exe"
```

To recreate a matched pre-optimization Rust test executable, export the local Phase 3 revision (unchanged production code) under the ignored study directory. Use its own locked manifest and a separate target directory. Save the candidate path before changing build directories.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
mkdir "$D/old-kernels" &&
git archive 57197aaa | tar -x -C "$D/old-kernels"
CARGO_TARGET_DIR="$PWD/$D/old-target" scripts/cargo-local.sh test --release --locked \
  --manifest-path "$D/old-kernels/Cargo.toml" -p fec-codec --lib --no-run 2>"$D/old-executable.log"
old=$(sed -n 's/^ *Executable .* (\(.*\))$/\1/p' "$D/old-executable.log")
"$P" "$B/cpu_operations.py" "$D/new-paired-kernels.jsonl" "$old" "$exe"
```

The first-word fixture has 16,200 encoded bytes followed by 16,200 little-endian FP64 LLRs. Use the direction prefix shown. Only full DS and US long codewords are supported. Warm preparation is outside the batch timer. The batch includes ordered result writes and hashing. Verification against the serial fingerprint follows the timer. Dispatch controls separately time empty workers writing the same result. Whole-process CPU and peak memory include initialization.

```bash
for side in downstream upstream; do
  levels="45 24 22"
  if [ "$side" = upstream ]; then levels="45 32 22"; fi
  for db in $levels; do
    word="$D/$side-$db-new.bin"
    MERLIN_FIRST_WORD="$word" PYTHONPATH="$D/next_probe" "$P" "$B/cpu_point.py" "$side" 50 256 "$db" 41 14232 50
    for workers in 1 2 4 8 16; do
      if [ "$workers" -le "$(nproc)" ]; then
        MERLIN_WORD="$word" MERLIN_WORKERS="$workers" /usr/bin/time -f '%M %P %e' "$exe" cpu_workers --ignored --nocapture
      fi
    done
  done
done
```

## Full historical gate and figures

Use an interpreter with the candidate wheel installed. The full audit saves one JSON object per key and exits nonzero on any historical discrepancy. Run the same command in the frozen environment for comparison. For disjoint partitions use `--part 0 --count 4` through part 3 with unique output paths. Compare by key, never by completion order. The recorded study identified 53 historical exceptions. None is allowlisted.

```bash
"$D/native/installed/bin/python" -B "$B/cpu_replay.py" "$D/new-archive.jsonl"
```

Regenerate all figures from the [versioned tables](data/README.md) in a fresh directory. The [renderer](../../../../tools/testing/fec_benchmark/cpu_figures.py) reads published summaries and requires an explicit host label. Use the matching environment and table schema for future studies.

```bash
MPLCONFIGDIR="$PWD/$D/mpl" local/doc-plots/bin/python "$B/cpu_figures.py" "$F/data" "$D/new-gallery" \
  --host "MERLIN 1.0.5    /    Ubuntu 22.04 VMware guest    /    Core Ultra 9 290HX Plus    /    16 vCPUs    /    release, FP64"
```
