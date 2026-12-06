# Incremental measurement import validation

[REQ-PNM-DROP-01](../../../requirements.md#req-pnm-drop-01) · [WB-PNM-DROP-01](../../checklist.md#task-wb-pnm-drop-01) · [Source owners and tests](design.md#source-and-test-owners)

## Incompatible inputs

The Rust suite uses genuine direction-specific fixture formats. It changes one
identity or coordinate at a time, so an otherwise decodable capture must fail for
the intended field. The tests check the diagnostic and the accepted original bytes.

| Case | Expected result |
| --- | --- |
| DS modem, channel, RF origin, spacing, first carrier, coverage, unsupported FFT or out-of-range capture time | Reject the incompatible file and preserve the accepted measurement. |
| Duplicate source, ambiguous epoch, wrong direction, corrupt or unsupported payload, saved project dropped as a measurement | Report the offending field or format. Leave accepted state intact. |
| Compatible profile, channel estimate and successive RxMER epochs, including reverse input order | Retain their exact originals. Use the available device and grid evidence. |
| US CMTS RxMER, UCD and Pre-Eq from different devices, channels or grids | Reject incompatible evidence. A UCD without a modem address supplies no modem association. |
| Pre-Eq snapshot, LastUpdate, wrong base, earlier update or inconsistent probe lineage | Retain valid snapshots for inspection. Require an actual compatible initial bank and explicit measured activation evidence before applying an update. |
| Reopen two incompatible captures with individually valid SHA-256 values | Reject in Rust and through the installed native Python API. |
| Mixed native batch, cancellation or tab change | Preserve compatible siblings after publication. Discard unpublished work after cancellation or retargeting. Leave the other direction and run gate unchanged. |

## Execution evidence

The direction-switch test checks the idle drop hint on both tabs and verifies that
each list fits at the 960-pixel Workbench minimum width.

Executed: `QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software "$QT_SDK_DIR/bin/qmltestrunner" -input apps/qt/tests/shell/tst_measurement_import.qml` — exit 0 — five Qt Test checks passed, including the direction switch and both rejection-dialog layouts.

Local Linux validation used Qt 6.8.3 and the repository's locked Rust toolchain.
All 174 input-crate unit and integration cases executed across the split runs
passed, including the 11 Rust admission cases. The separately gated exhaustive
downstream example sweep remained ignored. All seven installed-wheel Python project tests passed, including incompatible
originals with valid digests, bounded read-only loading, legacy originals, idle
cancellation and DS/US execution parity with a separately built Rust reference.

The desktop Rust suite passed 719 cases with two existing ignored cases. This
includes the mixed-batch, cancellation/retarget and upstream Save/Open tests.
The complete QML suite passed all 615 cases. The comparison tests use a wide dark window and a narrow light
window. They verify that Workbench and dropped values share a row, the batch
count advances to the second rejected file, missing metadata is omitted and
Cancel remains reachable. The native review uses an external GTK drag source,
file URLs and the release Workbench on X11. Generated logs and intermediate
captures stay under the ignored local development directory.

Rust formatting, input-crate and desktop Clippy and the Qt facade dependency check passed.
The canonical ARC range and integration traceability checks passed.

The full input-crate run exposed a pre-existing inventory omission. The tracked
11 dB downstream stress project from the preceding revision was missing from the
example manifest. The manifest now includes it, and the inventory test counts
it explicitly. The project and its scientific settings are unchanged.

The native [downstream mismatch](../../../images/workbench/pnm-drop-incompatible-downstream.png)
shows two accepted files and the two decoded MAC addresses at 1600 × 900.
The [upstream viewer](../../../images/workbench/pnm-drop-upstream-rxmer-light.png)
shows the dropped CMTS RxMER, physical carrier indices and original SHA-256 at
1024 × 690 in the light theme. The desktop Save/Open check compared the
embedded bytes and SHA-256 with the dropped file and reopened its RxMER viewer.
Dropping a downstream file there produced the [direction comparison](../../../images/workbench/pnm-drop-incompatible-upstream-light.png). Cancel kept
the accepted upstream file. A second rejection followed by confirmed Restart
cleared the upstream draft while the dirty downstream project remained accessible.

## Platform disposition

**USER IMPLEMENTATION REVIEW REQUIRED** for interactive Windows Explorer file
drops. Linux desktop evidence and URL tests cannot establish Windows behavior.
The parent checklist item remains open for that review.
