# Synthetic upstream IUC setup

This explicit simulation setup reuses the original
[full-channel upstream fixtures](../upstream-foundation/README.md). It does not
claim captured UCD/IUC/MAP assignments or real-device interoperability. Keep its
manifest and the original observation manifests with it.

`setup.json` advertises synthetic IUC 12 / 256-QAM and IUC 13 / 16-QAM. Both
use pilot pattern 8 and one six-symbol frame. MERLIN's public Basic builder
generates the canonical settings. The example then explicitly assigns the
synthetic modem alias, CM channel 5, ifIndex 16909060 and CMTS alias rather than
inferring their relationship. Its association interval is epoch 1800000000–
1800000008; its interpretation evidence declares the Boolean model as a
synthetic assumption, not normative exporter evidence.

The original 3800-carrier grid is retained: indices 148–3947 at 25 kHz, zero at
10 MHz. The final eight carriers (3940–3947) are explicitly unused in the setup,
leaving 237 complete 16-carrier minislots. Their original RxMER and coefficient
values are retained. No padding, resampling or silent source trimming occurs.
The initial current Pre-EQ A is unity. A missing bank means the engine's explicit
unity reset model, not a measured unity correction. Last-update PNN7 is rejected
as an initial current bank.

Generate into a new directory under ignored `local/`, then inspect the setup and
independent actual outcomes. The command refuses existing/outside-local output:

```bash
cd "${RAVEN_PROJECT_ROOT:?Load the project environment first}" &&
./scripts/cargo-local.sh run --locked -p viewer --features merlin-iuc \
  --example iuc_performance -- local/new-iuc-example
```

The example runs the pinned MERLIN public API, prints scalar summaries, and
exports full-carrier IUC performance with original provenance. Raw internal
waveform/word histories stay in Rust. Output retains the existing 16 MiB
no-clobber limit; oversized exports fail explicitly. Source-only example:
installer inclusion and native Windows/macOS acceptance are not asserted here.
See the [walkthrough](../../../../docs/ui/measurements/upstream-iuc-performance/README.md).
