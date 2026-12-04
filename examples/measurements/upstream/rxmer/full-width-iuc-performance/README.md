# Full-width CMTS upstream RxMER references

Each directory contains one synthetic CCAP-OSSI I18 Table 410 binary, its native MERLIN provenance sidecar (including the complete generator request), and statistics read back from that binary. All five IUC workbenches at the same spacing embed the same original bytes. The paired [workbenches](../../../../workbench/upstream/full-width-iuc-performance/README.md) open independently.

| Spacing | Physical carrier indices | Center frequencies (MHz) | Seed | SHA-256 of PNM bytes |
| --- | --- | --- | ---: | --- |
| [25 kHz](25khz/verification.json) | 152–3943 | 85.600–180.375 | 25181 | `bed2e5408479b8a26b5d10376e5797c7f0b128fcc96b32a635f3fdb18e171d5b` |
| [50 kHz](50khz/verification.json) | 76–1971 | 85.600–180.350 | 50181 | `a30b66a4d6fa812c07e3b661f68dfc64e50290016adedb8b9a9ee5b76fff68a4` |

The MERLIN RxMER Designer draws seeded Gaussian variation using ChaCha8 on consecutive active carrier centers. The fixture generator subtracts the least-squares mean and linear trend, scales the remaining variation to a population standard deviation of 0.5 dB, and adds the requested trend from 34 to 30 dB. The mean is 32 dB before PNM quantization. Each binary covers only active physical centers. The nominal 85–181 MHz OFDMA channel lies within the 5–204 MHz high split. The configured FFT carrier-zero center is 81.8 MHz.

| Spacing | Decoded mean (dB) | Detrended population SD (dB) | Fitted tilt (dB) | Decoded min–max (dB) | Maximum rounding difference (dB) |
| --- | ---: | ---: | ---: | --- | ---: |
| 25 kHz | 32.001516 | 0.504953 | −3.996890 | 28.75–35.50 | 0.124867 |
| 50 kHz | 31.998418 | 0.503102 | −4.005964 | 29.00–35.00 | 0.124960 |

The capture header uses integrated CCAP identity, one observation, and pre-equalization disabled. Native measured-experiment association applies each decoded target under the single-source policy. The channel has unity propagation and reset-unity pre-equalization. The saved workbench uses the same frame-flat pilot estimator and maximum of 50 LDPC iterations for every IUC.

The [selectable masters](../../../../workbench/upstream/full-width-iuc-performance/README.md) use the exact initial IUC 9 document and embedded capture for their spacing. The exporter writes each master alongside the five individual fixtures.

## Reproduce the artifacts

From a configured MERLIN development checkout, run the native input generator and desktop Save exporter. Each command requires a fresh output directory to preserve prior files. Qt compilation uses the same SDK selection as the desktop build helper.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
export MERLIN_FULL_WIDTH_INPUTS="$PWD/local/full-width-inputs-reproduced" &&
export MERLIN_FULL_WIDTH_PROJECTS="$PWD/local/full-width-projects-reproduced" &&
scripts/cargo-local.sh run --release --locked -p pnm-input \
  --example full_width_iuc_inputs -- "$MERLIN_FULL_WIDTH_INPUTS" &&
export QT_SDK_DIR="${QT_SDK_DIR:-$PWD/local/qt/6.8.3/gcc_64}" &&
export QMAKE="$QT_SDK_DIR/bin/qmake" QT_VERSION_MAJOR=6 &&
export LD_LIBRARY_PATH="$QT_SDK_DIR/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" &&
scripts/cargo-local.sh test --release --locked --manifest-path apps/qt/Cargo.toml \
  export_full_width_iuc_projects -- --ignored
```

The inputs directory contains each spacing's readable measured-experiment inputs and measurement artifacts. The projects directory contains the exact native Save files. To check seed reproducibility, header/geometry, quantization, embedded capture identity, all advertised loadings and restored exact-payload plans against the distributed files, run the targeted reference tests.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
scripts/cargo-local.sh test --release --locked -p pnm-input --example full_width_iuc_inputs
```

MERLIN generated these fixtures under [Apache-2.0](../../../../../LICENSE). [Upstream measurement guide](../../../../../docs/user/upstream/measurements.md)
