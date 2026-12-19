# PyPNM QAM reference resources

The tables and scaling factors are unchanged PyPNM inputs. The
[provenance record](provenance.json) identifies the repository, revision, import
date and SHA-256 of each file. [LICENSE](LICENSE) and [NOTICE](NOTICE) preserve
the upstream Apache-2.0 terms and attribution.

Rust build.rs validates the supported tables and compiles normalized static
I/Q lookup arrays into the library. Neither text parsing nor filesystem/database
access happens while opening a capture. Reference points use 1/sqrt(Es);
received s2.13 soft decisions are already normalized and are never rescaled.

8QAM_table.txt is preserved for provenance but intentionally not compiled:
its mean energy is 88, while the supplied 3-bit scaling factor is 10. It is not
one of the DsOfdmModulationType constellations. No invented correction is used.
2-QAM/BPSK is available as a reference but is not mapped to a data capture code.
The non-square 128/512/2048/8192-QAM geometries use the original tables.


The build also compiles nearest-symbol decision boundaries. Square-QAM cells use
halfway thresholds; cross-QAM includes diagonal corner boundaries. A build-only
Delaunay helper finds neighboring symbols; neither it nor a geometry database
runs when a capture opens. See the [conversion design](../../../../docs/development/qam-resources.md)
for formulas, generated output and validation.

## Refreshing the import

Compare the recorded commit with the proposed PyPNM revision. Copy only the
reviewed tables and scaling file from the upstream QAM directory, together
with the repository-root LICENSE and NOTICE. Compute the manifest digests
from that upstream revision and compare them with the local files. Record the
new revision and import date with the change. Keep generated arrays in the
Cargo output directory. Run the byte-integrity and QAM geometry checks:

```bash
python3 -m unittest discover -s tools/ci -p 'test_qam_import.py'
bash scripts/cargo-local.sh test --locked -p pnm --test test_qam
```
