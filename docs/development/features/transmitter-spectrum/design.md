# Transmitter readiness and OFDM spectrum

<a id="shared-hann-rbw"></a>
## Shared Hann RBW and spectrum Details

[WB-SPECTRUM-RBW-01](../../checklist.md#task-wb-spectrum-rbw-01) owns the [shared analyzer requirement](../../../requirements.md#req-wb-spectrum-rbw-01). At planning revision `b39fcb42`, downstream uses periodic Hann averaging on the PHY FFT grid. Upstream uses a rectangular window on the retained PHY FFT interval. The existing dBmV/Linear display has its own accepted evidence. Adjustable RBW requires new acquisition evidence for both directions.

**Measurement.** For a segment of `L` contiguous samples at rate `Fs`, the achieved RBW in Hz is the window's equivalent noise bandwidth, `Fs × sum(w²) / sum(w)²`. A periodic Hann gives `1.5 × Fs / L`. The FFT grid spacing is `Fs / Nfft`. Zero padding can refine that grid but cannot narrow the bandwidth of the retained segment. The estimator uses window-energy normalization for a two-sided complex-baseband PSD and averages power in linear units. This is an analyzer setting independent of the DOCSIS transmit window. [Spectrum analyzer RBW and normalized ENBW](https://www.mathworks.com/help/dsp/ref/spectrumanalyzer.html)

| Input and requested RBW | Periodic Hann segment | Expected ENBW |
| --- | ---: | ---: |
| Downstream, 204.8 MS/s, 30 kHz | 10,240 contiguous samples | 30,000 Hz |
| Upstream, 102.4 MS/s, 30 kHz | 5,120 contiguous samples | 30,000 Hz |
| Downstream / upstream, 60 kHz verification case | 5,120 / 2,560 contiguous samples | 60,000 Hz |

**Window selection.** Both analyzers open with Hann. Their Details popup also offers periodic Hamming, periodic Blackman and Rectangular. Rust uses each taper’s cosine coefficients to choose the nearest whole sample count for the requested ENBW. It calculates the achieved bandwidth from the resulting discrete weights. Each sample clock has a fixed FFT grid across these selections. Changing the window preserves the selected run, tap and zoom. [Periodic Hamming definition](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.windows.hamming.html) · [Periodic Blackman definition](https://docs.scipy.org/doc/scipy/reference/generated/scipy.signal.windows.blackman.html).

**Owners.** Reuse the [downstream estimator and normalization](../../../../crates/ofdm/src/signal_processing/waveform/spectrum.rs) and the [upstream retained sample and identity owner](../../../../crates/ofdma/src/instruments/observer.rs). Share the Hann measurement in [Rust DSP](../../../../crates/dsp/src/lib.rs), keeping the [downstream observation API](../../../../crates/ofdm/src/api/full_loop/instruments/spectrum.rs) and [upstream spectrum API](../../../../crates/ofdma/src/instruments/spectrum.rs) responsible for their respective taps, calibration, RF origin and finite sample budgets. Preserve the historical public operations, including upstream rectangular observations. Cover new public operations through native Python. The [downstream dialog](../../../../apps/qt/qml/downstream/instruments/spectrum/SpectrumAnalyzerDialog.qml) and [upstream dialog](../../../../apps/qt/qml/upstream/UpstreamSpectrumDialog.qml) share [plot presentation](../../../../apps/qt/qml/shared/instruments/SpectrumPlot.qml).

**Acceptance cases.** Open each analyzer on a runnable example and obtain an actual 30 kHz trace. Before acquisition, show the main-panel RBW selector with 30 kHz as the initial request. A short retained tap can be reanalyzed directly from that selector. Reject zero, negative and nonfinite RBW. Verify the bandwidth vectors at both 25 and 50 kHz PHY subcarrier spacing; an on-bin complex tone, integrated PSD, and agreement of a retained bin in Linear and dBmV. Test an RF cursor and zoom in frequency units across an RBW change, the downstream PLC frequency bounds, a short or discontinuous window and an invalid setting. Confirm that Details opens from both instruments, that the accepted RBW remains visible with Details closed, and that viewing or changing scale leaves the selected run intact. Record native Rust/Python results and inspected Linux Qt captures before closing the task.

## UI-SA-07: Plot metadata, footer actions and cable context

Move the FFT/sample-rate/window metadata into a compact theme-aware overlay
inside the shared SA plot, keeping viewport gestures available. Move Run
simulation into the lower-left footer; show Cancel preview only while the local
TX preview worker is active. Its scope is that preview, never main Stop.
Keep Full Span above the plot and Close at the lower right.

Organize the cable estimate into labeled grid rows for flat guard time, extra
cable path and two-way reflector distance. Explain VF and the distance assumption
briefly; retain the uniform-cable/zero-margin limitation and distinguish echo
distance from total plant reach. Reuse existing timing calculations unchanged.
SpectrumPlot.qml owns the metadata overlay, SpectrumAnalyzerDialog.qml the action
placement, and SymbolTimingPanel.qml the cable grid. Validate scoped QML behavior,
rebuild Qt once after edits and inspect actual dark VM screenshots. No DSP tests
or non-Qt builds are required for these presentation changes.

Implemented with all27 QML checks passing. Tests cover the footer Run action,
busy-only Cancel preview, metadata presence, unchanged radio/zoom interaction
and existing cable values. Native Ubuntu22.04/Qt6.8.3 review confirms the overlay,
footer placement, cable grid and custom unknown-VF state at1210x736 and960x640.
Wheel zoom works directly over the metadata overlay; Full Span restores the view.
Timing tick labels avoid the endpoint label at narrow widths. Dark guide images
are actual native captures and the native log has no QML warnings. The executable
is rebuilt using retained artifacts. No DSP source, numerical interpretation or
non-Qt build/test scope changed. The preceding radio task uses UI-SA-06; the
existing UI-SA-05 remains the receiver test-point task.

## UI-SA-06: Concise frequency-axis controls

Replace the shared SA frequency-axis dropdown with mutually exclusive Complex
baseband / Capture frequency mapping radio buttons. Remove the adjacent Frequency
axis caption and raw Tap identifier text. The named Test Point selector and dialog
title retain instrument identity. Hide the radio row for fixed physical FFT grids;
disable it without results. Axis changes preserve the selected bin window and
retained data and never dispatch a simulation. This is presentation only in
SpectrumAnalyzerDialog.qml. Validate focused QML behavior, rebuild Qt with retained
artifacts and capture the actual dark VM view; no processing tests are required.

Implemented and validated: all27 QML checks pass, including mutual exclusion,
baseband/capture labels, preservation of a zoomed bin window, no generation on
axis changes and disabled controls after result invalidation. The Qt executable
is rebuilt with retained artifacts and restarted in the Ubuntu22.04 VM. Actual
dark captures show both radio selections and mouse zoom/Full Span with no raw
Tap or Frequency axis text. Native logs contain no QML warnings. No Rust source
changed and no non-Qt compilation or processing tests were run for this task.

UI-TX-03 now routes Transmitter through its staged
[workbench](../transmitter-workbench/design.md), with the SA attached to TX Output.
The direct-open behavior described below records the original preview integration.

## UI-TX-01: Accepted-input readiness

Transmitter becomes ready when accepted OCD, DPD and PRBS-TX form a supported
Rust request. Missing prerequisites are yellow; unsupported/inconsistent accepted
settings are red with a diagnostic. Accepted input changes invalidate the previous
spectrum. Rejected drafts preserve it. The first preview follows the existing
live descriptor contract: Profile A ID 0; other IDs are not silently relabeled.

Source/profile adapters publish immutable typed snapshots to one GUI-thread
workbench session. The transmitter freezes these with OCD settings; QML never
relays payload/profile arrays. One single-channel workbench is supported.

## UI-TX-02: Bounded TX sample spectrum

Clicking Transmitter opens a reusable Spectrum Analyzer (SA) dialog and generates a bounded
Rust-worker preview, independently of the full-loop Start gate. Reuse source,
BCH/LDPC, bit/cell interleaving, NCP, PLC, pilots and WaveformTransmitter's IFFT,
prefix, window and overlap. No receiver/channel impairment runs. Prime history
with idle/filler before consuming source bits. Do not repeat or auto-fill files.

Use the existing safe Rust FFT on contiguous actual TX output. Average 32
periodic-Hann windows with 50% overlap in linear power. FFT size is 8192/4096,
sample rate 204.8 Msamples/s. For unitary FFT Y, window energy U and sample rate
Fs, PSD is `N * |Y|² / (Fs * U)`. Its integral gives window-normalized sample
power. Units are normalized complex-baseband PSD, not calibrated dBm/dBmV or RF
compliance. Hann/averaging are application choices, separate from the unchanged
PHY I20 §7.5.8 transmitter window (text evidence, PDF pp135–136; no new rendered
PDF verification is claimed).

The signal is complex baseband I/Q; no RF upconversion occurs. The default
frequency axis is centered at DC, spanning -Fs/2 through Fs/2 minus one bin.
An optional capture-frequency mapping labels those same bins using the profile's
physical frequency origin, without changing any samples. The reusable
SpectrumAnalyzerDialog/SpectrumPlot and Rust spectrum estimator are independent
of TX orchestration. Each adapter supplies its tap identity and sample snapshot;
the first connected tap is `tx.overlap_add.samples`. Future channel/RX taps must
retain their own reference plane, units, sample identity and cancellation owner.

Retain bounded samples/full PSD in Rust. Viewports contain at most 2048 min/max
buckets preserving narrow peaks/notches, plus formatted axes/readouts. Qt draws
traces and transient zoom/selection only. At most one worker runs; Cancel/close
requests cooperative cancellation, progress is polled, and stale results discard.

```mermaid
flowchart LR
    INPUTS["Accepted OCD / DPD / source"] --> REQUEST["Frozen Rust TX request"]
    REQUEST --> TX["Existing coding, signaling and OFDM TX"]
    TX --> SAMPLES["Actual samples before channel"]
    SAMPLES --> FFT["Rust Hann / FFT / averaging"]
    FFT --> VIEW["Bounded min/max viewport"] --> QT["Qt analyzer"]
```

Validation: independent tone/Parseval checks at both spacings, demo profile/source
generation, cancellation and immutable/decimated result checks; scoped adapter/QML
checks and dark VM screenshots. UI-TX-01 and UI-TX-02 are implemented.
See [validation](validation.md) and the [SA user guide](../../../user/spectrum-analyzer.md).
Full-loop jobs, additional taps, continuous acquisition, calibrated RF levels and
other Ubuntu runtime targets remain separate work.

## UI-SA-03: Empty lower panel

Historical intermediate layout; UI-SA-04 below now occupies this space.

Remove visible selection readout, trace explanation, sample bookkeeping,
completion status and baseband disclaimer from below the plot. Reserve that
space as an empty panel for future work. Simulation results remain unchanged
in Rust. Selection still anchors zoom and supports the plot's accessibility
description; generation diagnostics are available on the generate button's
tooltip/accessibility description. No numerical or source lifecycle changes.
Validate the shared SA layout with Qt checks and updated actual VM screenshots.

## UI-SA-04: Symbol timing and cable echo budget

Original proposal: use the reserved lower panel for a selected-symbol timing overview,
a CP/roll-off zoom, actual sample trace and optional window overlay. Mark the
symbol and useful FFT starts. The first graphic illustrates timing/window shape
only, not an acquired waveform. Keep actual samples, window coefficients, symbol
identity and derived values in Rust; Qt draws bounded viewports.

For this windowed TX geometry, the ideal flat guard budget is
`Tguard = (Ncp - Nrp) / Fs`, before reserving receiver timing margin. This is an
engineering derivation from the non-overlapping flat segment, not a normative
guarantee of echo immunity. PHY I20 §7.5.8.1, PDF p135, delegates window insertion
to §7.4.10.1; §7.4.10.2.1, PDF p70, explains the shrinking flat interval. Evidence
was read from the pinned text extraction; no rendered PDF check is claimed.

For uniform cable, `Lextra = c * VF * Tguard`; a two-way reflection between
discontinuities separated by D has `D = Lextra / 2`. This distance is not plant
reach or a general distance-to-fault result. Mixed segments require summed
propagation delays. Unknown topology/VF must remain unknown. Echo amplitude,
equalization, timing error and precursors affect actual receiver performance.

Cable selection must identify manufacturer/model and editable nominal VF; do not
assign one universal VF to RG-6 or RG-11. Examples:
[Belden 1694WB](https://www.belden.com/products/cable/coax-triax-cable/75-ohm-coax-cable/1694wb)
uses nominal VF 0.82;
[CommScope P3 500](https://www.commscope.com/globalassets/digizuite/114447-p360-5341603-external.pdf)
uses 0.87. With CP512/RP128 at 204.8 MS/s, the ideal budget is 1.875 µs:
1512.2/1604.5 ft extra path, respectively, or 756.1/802.2 ft two-way spacing.
The compact window-timing panel, cable selector and shared Rust echo-budget API
are now implemented below. Actual I/Q waveform inspection remains pending; do not
label the coefficient plot as an acquired signal.

### UI-SA-04 implementation approach

Fit a compact two-column timing/window and cable-budget panel below the PSD.
Reuse TransmitWindow coefficients, not a decorative signal trace. The chart
shows CP-start zoom with a full-symbol timing summary; explicitly label window
coefficient rather than voltage. Reusable Rust waveform timing models own all
geometry, normalization, µs/feet conversion and input validation. The Qt adapter
uses the result's frozen settings, never current drafts, and returns a bounded
display document. Before generation/invalidation, hide stale timing. Cable model
and optional custom VF are display-only; neither reruns DSP nor alters samples.
Use nominal VF 0.82/0.87 source references above and permit custom values in (0,1].
Zero reserved timing margin is explicit. Test independent arithmetic, input bounds,
all allowed CP/RP pairs and Qt presentation/VM sizes.

UI-SA-04 completion: implemented SymbolTimingPanel.qml with the shared Rust
waveform timing API and a focused Qt display query. Completed results retain
their own TransmissionSettings; display never borrows a newer draft. Independent
core tests, Qt checks and actual VM normal/minimum-size review pass. See
[validation](validation.md#ui-sa-04-integrated-timingwindow-and-cable-panel) and
[user guide](../../../user/spectrum-analyzer.md#symbol-timing-and-cable-echo-budget).

## SA-PLC-01: shade the frozen PLC carrier region

Annotate all shared TX/channel/RX time-sample spectrum views from their frozen
validated CarrierLayout. Rust finds the first and last PLC bins and clips their
normalized coordinates to the exact viewport. This is one continuous first–last
region, not individual carrier stripes or the surrounding PLC neighborhood.
QML draws a translucent region below the trace with visible edge/PLC labeling,
leaving PSD/power unchanged. Coordinates remain aligned under baseband/capture
axis selection, zoom and pan. No profile/layout means no inferred shading.
RX FFT Bin Power supplies the same band from the frozen layout delivered by
`physical_bins(RxFft)`. Convert retained offsets to absolute bin positions before
clipping. A single visible PLC carrier projects to its plotted midpoint in a
one-bin view. FFT-bin power retains its own units and original frequency ticks.
Verify full/partial/outside windows, both spacings, changed PLC placement and
both themes through targeted Rust/QML checks.

Validation: focused Rust PLC bounds and shared-axis integration checks pass,
as do the QML shading/contrast checks, native Qt build, formatting and scoped
Clippy. Coverage includes both carrier spacings and clipped/outside viewports.
The full test suite was not run for this change.

## Periodic analysis window selection

[Architecture](../../../architecture.md#shared-spectrum-windows) · [Requirement](../../../requirements.md#req-wb-spectrum-window-01) · [Checklist](../../checklist.md#task-wb-spectrum-window-01) · [Saved JSON](../../../user/spectrum-analyzer.md#saved-analyzer-settings).

The [Rust window model](../../../../crates/dsp/src/spectrum/window.rs) owns the enum, wire names, valid shape parameters and correction factors. The [acquisition plan](../../../../crates/dsp/src/spectrum.rs) samples each periodic window and derives measurements directly from its coefficients. On the downstream and upstream clocks the independent analysis grids contain 32,768 and 16,384 bins respectively. Both clocks yield 6.25 kHz bin spacing. A common grid per clock preserves cursor positions while switching windows. The waveform and legacy numerology-based API use their existing transforms.

Kaiser uses a bounded modified-Bessel series. A numerical ENBW estimate selects the segment length, then the final sample coefficients determine all reported gains. A short recording reports unavailability for the selected window and RBW. Selecting a wider bandwidth can admit the same retained samples. [Independent reference and execution evidence](validation.md#window-selection).
