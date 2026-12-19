# Synthetic CMTS RxMER temporal collection

This is a deterministic synthetic extension of the
[full-channel upstream baseline](../upstream-foundation/README.md), not a field
capture. Keep `manifest.json` beside the binaries for source hashes and expected
results. Select the **captures/** directory for the nine-input import example.

Four compatible captures share the baseline's 3800-carrier, 25 kHz grid, CM,
CCAP/RPD identity and full-width ifIndex. Their epochs increase by 30 seconds;
their names deliberately do not sort in capture order. Quarter-dB changes are
0, +1, −1 and +2 encoded steps. At an ordinary carrier the expected minimum is
baseline−0.25 dB, arithmetic mean baseline+0.125 dB and maximum baseline+0.5 dB.
Missing readings are omitted from the divisor, never converted to zero. Carrier
70 is missing in every capture; the last frame also omits 5, 1000, 2000 and 3799.

Two other valid captures must form separate groups: one changes the grid, the
other changes CCAP identity. An exact duplicate counts once. A synthetic PNN4
is valid downstream input but is skipped by the upstream importer. The truncated
PNN105 is an intentional parse failure. Expected import: six accepted captures,
three groups, one duplicate and two skipped inputs. The main group has four
frames. These negative examples are not successful capture examples.

The source generator delegates binary reconstruction to the existing Rust codec.
It reuses the Phase 2 baseline and deterministic shuffle; it does not infer
channel/ifIndex equivalence or IUC assignments. Regenerate into a new ignored
directory; existing destinations and paths outside `local/` are refused:

```bash
cd "${RAVEN_PROJECT_ROOT:?Load the project environment first}" &&
./scripts/cargo-local.sh run --locked -p viewer --example upstream_fixtures -- \
  local/new-upstream-collection --collection
```

The generated collection is under the requested output directory. Review hashes before
adopting a replacement. Tests construct archives temporarily; no prebuilt archive
or installer-payload change is introduced here. See the
[collection walkthrough](../../../../docs/ui/measurements/cmts-upstream-rxmer/collections.md).
