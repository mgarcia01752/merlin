# Upstream QAM references and actual stage pairs

[Upstream models](README.md) · [Receiver](receiver.md) ·
[Received response](receiver-estimates.md)

Raw QAM preserves actual stage I/Q and original run, grant, frame, symbol,
carrier, role and loading. The normalized view adds backend-derived unit-reference
values and canonical upstream source labels. It never replaces an observation
with its nearest ideal point.

```mermaid
flowchart LR
  T[TX grid before C] --> R[Actual points and original role gains]
  E[RX equalized after role gain removal] --> R
  R --> V[Rust unit-reference view]
  M[Canonical upstream mapper] --> V
  L[Original left-stage history] --> P[Exact physical-coordinate pairing]
  Q[Original right-stage history] --> P
```

`qam_constellation(...)` supports TX grid before C and actual equalized RX.
TX normalization removes its original recorded ResourcePlan role gain; receiver
values are already at unit reference. Samples pair each unchanged raw point with
its normalized value and divisor. References use the upstream mapper and MSB-first
labels. Known pilots retain zero payload loading with BPSK reference geometry.

Pre-Eq output and raw RX FFT have different physical planes. Unit-reference
overlays reject those selections rather than guessing stationary C/H or borrowing
configured truth. Their actual raw `qam(...)` data remains available. Normalized
queries report the whole retained matching available count and display capping;
this does not establish full receive coverage.

### Average MER in the QAM window

After running the upstream workbench, open **CMTS Receiver → RX QAM**. The in-plot **Avg MER** and **RMS EVM** readings use the selected loading and tap. The backend calculates `RMS EVM (%) = 100 × √(total error energy / total reference energy)`. For example, select IUC 12 for the run and eight payload bits per cell in the equalized view to inspect its 256-QAM data. **Details** shows how many of the selected retained cells had a matched transmitted reference. Zoom and the limit on drawn markers leave that population unchanged.

The backend sums transmitted symbol energy and squared I/Q error before converting their ratio to dB. Raw FFT includes channel distortion. Equalized I/Q uses the reference after role-gain removal. Pre-Eq output compares the corrected grid with its transmitted input, so intentional correction contributes to the difference. TX grid alone has no independent comparison. A paired view reports both stages over only their common physical coordinates. The readout is independent of LLR confidence and configured RxMER.

In the [50 kHz IUC 12 example](../../../examples/workbench/upstream/full-width-iuc-performance/50khz/iuc-12.merlin.json), a 1,501-bit test run gave 32.70 dB over 5,868 matched retained 256-QAM cells. The chart drew 2,048 markers.

![Upstream equalized 256-QAM with Avg MER and RMS EVM](../../images/workbench/upstream-qam-mer-iuc12-dark.png)

With an existing report and the relevant taps retained:

```rust,ignore
use merlin::upstream::{QamConstellationRequest, QamPairRequest, Tap};

let view = report.qam_constellation(QamConstellationRequest::default())?;
let pairs = report.qam_pairing(QamPairRequest::default())?;
let mer = report.qam_mer(Tap::RxEqualized, Some(8))?;
```

```python
view = report.qam_constellation()
pairs = report.qam_pairing()
mer = report.qam_mer("RxEqualized", loading=8)
pilots = report.qam_constellation("TxGrid", loading=0)
```

Pairing matches exact run/generation/grant/frame/symbol/physical-carrier
coordinates. It returns unchanged points in left retention order, whole retained
selected/matched/unpaired counts and capping. Each stage keeps its own amplitude
plane. There is no source replay, interpolation or inferred waveform alignment.
These counts are separate from FEC/source denominators. Empty or partial retained
histories can have no pairs without claiming successful recovery.

Select both taps in ExperimentOptions before running. Default experiments retain
TX waveform output and equalized RX data, rather than every scientific tap.
Unretained stages are unavailable. Actual-point, reference and pair-copy policies
each currently have a 4096 ceiling, with separate owners and purposes. A reference
budget must hold the complete constellation; it never truncates labels or changes
modulation. Invalid limits and unavailable/unsupported selections reject before
copying. Owned results survive session/report disposal and later runs. Python
releases the GIL while Rust performs projection, association and serialization.

[Actual received-pilot estimates](receiver-estimates.md) also provide backend
amplitude dB and principal phase radians. Missing and exact-zero estimates have
no logarithmic or phase reading, without a display floor or zero-phase fiction.
Configured transfers and periodic impulses remain separate [diagnostics](response.md).

See the [Rust-process example](../../../crates/ofdma/examples/upstream_qam_views.rs)
and [implementation record](../../development/features/unified-qt-workbench/design.md#uiu-api-04-constellation-pairing-and-received-response-display-unit).
