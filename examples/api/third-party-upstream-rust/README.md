# Standalone upstream Rust consumer

This application depends on the public `merlin` facade with the `native-input`
feature. Cargo uses the relative MERLIN source path in `Cargo.toml`. When copying
this directory into another application, set that dependency path to your MERLIN
checkout's `crates/merlin` directory. Keep the lockfile with the application.

Build with the checkout's supported Rust toolchain. Cargo can also build this independent
manifest directly. The acceptance host used Rust 1.85.1.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
scripts/cargo-local.sh build --release --locked \
  --manifest-path examples/api/third-party-upstream-rust/Cargo.toml
```

With Cargo's default target directory for this standalone manifest, run one
of the following commands from the MERLIN root. Both print a JSON report to
standard output. Each full-width example executes a real 1 MiB transfer.

```bash
consumer=examples/api/third-party-upstream-rust/target/release/merlin-upstream-consumer
"$consumer" programmatic \
  examples/api/upstream-full-width/25khz/basic.json \
  examples/measurements/upstream/rxmer/full-width-iuc-performance/25khz 13
"$consumer" saved \
  examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json
```

The programmatic command takes the Basic recipe, the synthetic measurement
directory and the advertised IUC to transmit. Its companion `experiment.json`
contains the association, exact payload policy, runtime and receiver budgets.
The saved command takes only the project. Neither command needs Qt.

In the structured result, `execution_plan` describes the planned schedule.
`execution` gives actual progress. `performance.fec` includes clean, corrected
and uncorrectable codeword counts and the iteration histogram. Each
`performance.carriers` row retains its physical frequency and separates
configured RxMER from observed receiver MER. `verification.bit_errors`,
`verification.compared_source_bits` and `verification.ber` come from the
independent PRBS comparison. Unavailable MER, BER and receiver projections
retain their native null states. A completed run can have uncorrectable words.

[Public project contract](../../../docs/user/api/projects.md) ·
[Upstream configuration and session](../../../docs/user/upstream/session.md)
