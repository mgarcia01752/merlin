# Upstream CMTS RxMER

| Input | How to use it |
| --- | --- |
| [25 kHz](ccap-25khz.hex) and [50 kHz](ccap-50khz.hex) literal vectors | Authored CCAP major-2 PNM octets in hex preserve the subgrid and unavailable readings. Run `scripts/cargo-local.sh run --locked -p pnm-input --example inspect_rxmer` to decode both. [Origin, license and file hashes](../README.md). |
| [Generator and Designer](generated/README.md) | Regenerate deterministic synthetic binaries and their provenance from the supplied requests. |
| [Full-width IUC references](full-width-iuc-performance/README.md) | Inspect generated CMTS RxMER binaries, sidecars and decoded statistics used by the 25/50 kHz IUC workbenches. |

[Upstream measurement guide](../../../../docs/user/upstream/measurements.md) · [Synthetic RxMER guide](../../../../docs/user/upstream/synthetic-rxmer.md)
