# Reproduce the upstream investigation

[Findings](report.md) · [Evidence and commands](design.md) · [Runtime matrix](runtime.md)

Use the repository development environment and an installed MERLIN wheel or a locked local release snapshot. Use fresh ignored output directories. Archival binary reproduction requires the preserved local wheel, driver and userspaces. No network or publication is part of the test.

## Routine and extended checks

The [regression driver](../../../../tools/testing/fec_benchmark/upstream_regression.py) uses the existing baseline verifier, native adapters and comparator. The default seven rows include both iteration exceptions, the classification change, low-order QAM, shortening and two controls. Extended mode covers all 53 and the 12 unique controls. Both commands return nonzero on historical differences. The separate diagnostic mode checks a **named** runtime fingerprint and prints archive failures even when its own comparison succeeds. Do not use it as acceptance.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}"
P=local/qa/bin/python
B=tools/testing/fec_benchmark
T=tools/testing/upstream_audit
F=docs/development/features/upstream-audit
D=docs/development/local/cpu-fec
L=docs/development/local/upstream-audit
mkdir -p "$L"
"$P" -B "$B/cpu_build.py" cleanAudit --plain --revision 29427372
export PYTHONPATH="$PWD/$D/cleanAudit"
"$P" -B "$B/upstream_regression.py"
"$P" -B "$B/upstream_regression.py" --extended
"$P" -B "$B/upstream_regression.py" --extended --diagnostic 22
"$P" -B "$B/cpu_replay.py" "$L/all-host.jsonl"
```

Repeat the full replay with plain d61ce9ce under its own identifier. Audit partitions use --count 4 and --part 0 through 3. Compare unique key maps, including shaped errors. The [CPU instructions](../cpu-fec/reproduce.md) give timing and kernel commands. The host full comparison must retain exit 1 until actual acceptance.

## Runtime intervention and stage replay

On the measured 22.04 x86-64 VM, extract the checked Ubuntu Base tarball into L/24.04 and verify [library identities](data/runtime.csv). Replace 24.04 with 26.04 for the additional control. Use a separate process per case. The loader selects a different userspace library path on the same kernel. The diagnostic shim opens the host math library and never ships with MERLIN.

```bash
lib="$PWD/$L/24.04/usr/lib/x86_64-linux-gnu"
loader=("$lib/ld-linux-x86-64.so.2" --library-path "$lib")
py=$(readlink -f "$P")
gcc -O2 -fPIC -Wall -Werror -shared "$T/substitute.c" -ldl -o "$L/host-tanh.so"
gcc -O2 -fPIC -Wall -Werror -shared -DROOTS "$T/substitute.c" -ldl -o "$L/host-sincos.so"
"${loader[@]}" "$py" -B "$B/cpu_replay.py" "$L/all-alt.jsonl"
for symbols in "" "$L/host-tanh.so" "$L/host-sincos.so" "$L/host-tanh.so:$L/host-sincos.so"; do
  LD_PRELOAD="$symbols" "${loader[@]}" "$py" -B "$B/upstream_regression.py" --extended
done
"$P" -B "$B/upstream_trace.py" traceAudit
export PYTHONPATH="$PWD/$D/traceAudit"
while read -r index rest; do
  "$P" -B "$B/upstream_regression.py" --index "$index" --diagnostic 22 --capture "$L/new22/$index"
  "${loader[@]}" "$py" -B "$B/upstream_regression.py" --index "$index" --diagnostic 24 --capture "$L/new24/$index"
  local/doc-plots/bin/python "$T/compare.py" "$L/new24/$index" "$L/new22/$index" >"$L/compare-$index.jsonl"
done <"$F/data/words.txt"
"$P" -B "$T/noise.py" local/cargo/registry/src/*/rand_distr-0.5.1/src/ziggurat_tables.rs "$L/new24/"*
```

The word list includes three exploratory cases outside the default cohort. Index 12 is an inverse-direction case. For those use the recorded per-runtime identifiers in the [additional evidence](data/detail.csv) and [matrix](data/matrix.csv). A diagnostic failure is evidence to investigate. Keep actual vectors. The writer appends in one serial process. Always use empty, unique directories.

## Isolated decoder

The [700 wire values](data/short.csv) are the exact FP64 bits from row 920 word four, starting at wire offset 23,260. SHA-256 of the 5,600 little-endian bytes is 6dcb64c339f11c4b9036c09e50e0bc42d8af452b032288f623177e9a863cfa8e. The [small test](../../../../tools/testing/upstream_audit/fixture.rs) asserts fresh, repeated and independently constructed results. The [full example](../../../../tools/testing/upstream_audit/isolated.rs) writes mother decisions at each sampled cap. Run each input tree with each math runtime and compare decision files by index, word and cap.

```bash
mkdir "$L/codec"
git archive 29427372 -- Cargo.toml Cargo.lock crates third-party VERSION resources schemas | tar xf - -C "$L/codec"
cp "$T/fixture.rs" "$T/isolated.rs" "$L/codec/crates/fec-codec/examples/"
export CARGO_TARGET_DIR="$PWD/$L/codec-target"
scripts/cargo-local.sh build --locked --release -p fec-codec --manifest-path "$L/codec/Cargo.toml" --example fixture --example isolated
exe="$CARGO_TARGET_DIR/release/examples"
"$exe/fixture" "$F/data/short.csv" 22
"${loader[@]}" "$exe/fixture" "$F/data/short.csv" 24
for v in 22 24; do
  "$exe/isolated" "$L/new$v" "$L/dec-$v-22" "$F/data/words.txt" >"$L/dec-$v-22.csv"
  "${loader[@]}" "$exe/isolated" "$L/new$v" "$L/dec-$v-24" "$F/data/words.txt" >"$L/dec-$v-24.csv"
done
```

The original historical intermediary samples do not exist in Git. Compare reconstructed streams to the checked-in records. Hash the ordered raw bytes before displaying any summary. For the original binary extract run.py, native_points.py and checkpoints.py from 77701850 via git show, put those on PYTHONPATH with the retained 0.8.4 wheel, and invoke run.execute with the immutable point fields and examples/cli/upstream. Hash returned objects with checkpoints.identity. All substitutions must use that same engine and driver within a comparison.
