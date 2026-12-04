# Upstream CM pre-equalization

[applied.hex](applied.hex) carries the applied complex correction in s2.13 format. [last-update.hex](last-update.hex) carries the last update in s1.14 format. Both are authored PNM byte strings written as hex. They describe cable-modem transmit correction before propagation. Inspect the decoded records with the Rust tests `scripts/cargo-local.sh test --locked -p pnm-input --test upstream_pre_eq`. For an associated playback example use the [capture cohort](../measured/README.md).

[Source revision, license and file hashes](../README.md) · [CM Pre-Eq guide](../../../../docs/user/upstream/measurements.md#inspect-cm-pre-eq-before-start)

For capture-series playback, open the [reported applied snapshots](../../../workbench/upstream/pre-eq-packed-snapshots/README.md) or the [multipart SET and ADJUST example](../../../workbench/upstream/pre-eq-multipart-ranging/README.md). Each project documents the timing it can establish from its sources.
