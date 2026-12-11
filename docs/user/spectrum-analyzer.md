# Spectrum Analyzer (SA)

The SA is a reusable workbench window for time-domain complex I/Q test points.
Its first connection is **TX output**, after cyclic prefix, windowing and
overlap-add and before channel impairments. TX IFFT/prefix/window and receiver
input/framed/useful/FFT-bin views are also connected. The FFT and all signal calculations run in Rust; Qt draws the
bounded trace and handles selection/zoom.

Accept OCD, DPD Profile A (ID 0) and PRBS-TX source settings. Transmitter turns
green when these form a supported Rust request. Click **Transmitter**, then
**Spectrum Analyzer** directly below **TX Output** in the staged
[Transmitter workbench](transmitter-workbench.md). After main Start completes,
the SA reads that run's actual selected TX samples. Before a completed run,
TX Output can generate its independent preview; **Run simulation** regenerates
that preview from frozen source settings. This does not start the full closed
loop. Opening the SA while the main run is busy never starts another preview.

Use **Resolution bandwidth (RBW)** above the graph to change bandwidth. Open **Details**, next to **Close**, to select a window or switch between dBmV and Linear. Both directions start at **30 kHz RBW**.
The **Window function** dropdown offers eight periodic tapers. **Hann** is the default. **Kaiser** adds an editable beta field. Each change reanalyzes the available time samples. See [window names and JSON examples](#saved-analyzer-settings). The plot shows the achieved RBW for the selected window. The Details grid separates settings, calibration and observation metadata, including the sample rate, FFT size,
averaging, voltage reference and acquisition plane. Upstream also gives the
run and grant identity. Close Details to return to the same trace.

Select 60 or 120 kHz for a shorter analysis window. The analyzer reads complete
contiguous windows from the selected tap. For a short retained stage, choose a
wider bandwidth. The PHY settings and the original recording stay intact.
Downstream's **Run simulation** and **Cancel preview** operate on the separate
TX preview. The main Workbench **Stop** controls the full simulation.

![Actual shared SA showing TX baseband output](../images/workbench/sa-tx-baseband-dark.png)

The shaded **PLC** region spans the first through last PLC carrier in the frozen
layout used for the displayed waveform. It follows zoom/pan and remains aligned
when switching between baseband and capture-frequency labels. The surrounding
PLC neighborhood is not shaded. On a full-span plot the band can be narrow; zoom
over it for detail. In **Receiver → Spectrum Analyzer → RX FFT Bin Power**, the
same band identifies the PLC carriers on the receiver’s physical FFT grid. The
trace and cursor still report power per bin.

The signal is **complex baseband**, centered at DC. There is no RF upconversion.
Baseband describes the frequency range around zero; complex describes its I/Q
representation, which retains amplitude and phase and distinguishes positive
from negative frequency offsets. It is the same baseband signal, not another band.
The default axis shows positive and negative frequency offset: the downstream 32,768-bin analysis grid spans −102.4 through +102.39375 MHz. **Capture frequency mapping**
instead labels the same bins using the selected capture's frequency origin.
Changing the axis never changes or upconverts samples.

Choose **Complex baseband** or **Capture frequency mapping** with the radio
buttons above the plot. The choice preserves any zoomed bin range and does not
rerun the simulation. The old Frequency axis caption and raw Tap text are removed;
the named Test Point selector identifies the signal. Fixed RX FFT-bin views hide
the axis choices.

![The same PSD with capture frequency labels](../images/workbench/sa-tx-mapped-dark.png)

Select **dBmV** (default) for power spectral density in dBmV/Hz or **Linear** for mV²/Hz. Both Workbenches use the same Y-axis controls. The trace, tick labels and cursor change together at the current zoom. A configured downstream CMTS transmitter level in dBmV per 6 MHz supplies the electrical reference. Otherwise the plot explicitly uses a simulator reference of 1 mV RMS per normalized amplitude unit, as upstream does. The frequency mapping and the separate integrated channel-power reading are independent of this display setting.

Generation uses actual selected PRBS/file bits, existing FEC/control coding,
mapping, interleaving, pilots and OFDM synthesis. Idle priming establishes
interleaver history before consuming source bits. A finite file is sent once;
accepted optional fill is honored, with idle/filler after EOF. Generated source
bit counts include queued preview words and do not prove full transmission or
recovery. No receiver runs for this preview.

Both analyzers use 50% overlap, averaging up to 32
complete windows in linear power. At 30 kHz RBW the default Hann acquisition requires
10,240 consecutive downstream samples or 5,120 upstream samples. The independent
FFT grid preserves the frequency coordinates at each supported bandwidth.
The analysis window is separate from the transmitter's roll-off window.

For API access, upstream Rust and Python reports expose `windowed_spectrum(tap, rbw_hz)`.
Downstream Rust exposes `windowed_spectrum` on a full-loop result and on a transmitter
preview. Downstream Python accepts the keyword `rbw_hz` and optional `window=SpectrumWindow.HAMMING` in `calibrated_spectrum`
and the full-loop `channel_spectrum` operation. Omitting the keyword keeps the
original PHY-grid acquisition. Upstream `spectrum(tap, spacing_khz)` retains its
original rectangular-window contract.

Both Rust directions accept `SpectrumSettings` and the shared `SpectrumWindow` enum.
Typed Python callers use the string-backed enum and the unit types in
`merlin.types`. For example, given an upstream report with retained receiver samples:

```python
from merlin.common import SpectrumWindow
from merlin.types import ResolutionBandwidthHz

rbw = ResolutionBandwidthHz(60_000)
trace = report.windowed_spectrum("RxInput", rbw, SpectrumWindow.KAISER, beta=12)
```

For calibration alone, pass the waveform's `SampleRateHz` to
`merlin.common.SpectrumCalibration`. Omitting the window and bandwidth selects
Hann and 30 kHz. Its `properties` describe the acquisition and its
`levels(linear_density)` returns tone levels for a bin-centered complex sinusoid.
Existing calls using ordinary integers and supported window strings still work.
Saved projects use lower-case wire values such as `"blackman_harris"`.

Scroll the mouse wheel over the trace to zoom in/out around the pointer. Drag
left or right with the left mouse button to select a frequency range; the shaded
band previews the selection. **Full Span** restores the entire retained spectrum.
Zoom In/Out buttons have been removed. Click the plot and use +/- to zoom or Home
to reset; Left/Right selects a bin group. The same controls apply to TX and RX SA
test points and the RxMER/Channel Estimate measurement viewers. Navigation does
not rerun the simulation.

![Mouse-driven SA with Full Span](../images/workbench/sa-mouse-zoom-dark.png)

Hover or use Left/Right on the plot to select a bin group. The trace shows each
group's peak and a min/max envelope; full-resolution FFT data stays in Rust.
Mouse gestures and **Full Span** query new bounded views without
regenerating the signal. At close zoom, individual bins become visible. Zero
power remains explicit in retained Rust data; the finite drawing floor is visual only.
The area below the frequency axis now contains the symbol-timing and cable panel.
Sample counts, selection text and completion messages remain omitted. Generation
status and diagnostics are available in the Run simulation button tooltip.

**Cancel** or closing the SA requests cooperative worker cancellation. The UI
remains responsive. Previous complete results stay available if inputs have not
changed. Applying new source, profile or OCD settings cancels older work and
invalidates its spectrum; rejected edits and Cancel preserve accepted state.
Only one preview worker runs at a time. Settings/results are session-only.

```mermaid
flowchart LR
    INPUT["Accepted source / OCD / DPD"] --> TX["Rust TX stages"]
    TX --> TAP["tx.overlap_add.samples: complex baseband"]
    TAP --> SA["Shared Rust FFT / PSD"]
    SA --> VIEW["Bounded min/max view"] --> QT["Shared SA window"]
    FUTURE["Future channel/RX time-sample taps"] -.-> SA
```

See [workbench readiness](workbench.md), [PRBS-TX](source-input.md) and
[design and validation](../development/features/transmitter-spectrum/design.md).

## Symbol timing and cable echo budget

Below the PSD, **Symbol Timing · Two Symbols** shows two complete transmit
windows on one real time axis. Click the graph, or focus it and press Space or
Enter, to open **Symbol Timing**. Drag the lower-right corner to resize the
popup. It contains a full-duration view and an enlarged CP view. Amber marks
the overlap; teal marks the remaining usable flat guard. The labeled CP end
is the FFT start, not the edge of the plot. Symbol 1 is solid, Symbol 2 dashed,
and the overlap sum dotted.
Hover for the displayed time and actual window weights. These are dimensionless
weights, not the time-domain I/Q signal amplitude.

The source label identifies **Completed run**, **Transmitter preview** or
**Current configuration**. Completed results retain the settings that produced
their samples. After applying new settings, the accepted current configuration
can be inspected without running payload simulation. Draft edits do not change
the graph. The full time scale stays fixed for each FFT size; CP changes move
symbol starts and roll-off changes alter the taper/overlap width. The detail
view keeps a fixed span relative to the second-symbol start so roll-off changes
remain visible. It includes the full CP and some FFT time after it. CP minus
roll-off is the flat guard interval. With an 8192-sample FFT and CP512/RP128,
the second symbol starts at 42.500 µs, overlap ends at 43.125 µs and the CP ends at 45.000 µs.
The usable guard is therefore 1.875 µs; useful FFT time begins at 45.000 µs.

![Expanded symbol timing and overlap](../images/workbench/symbol-timing-expanded-dark.png)

Select **Belden 1694WB RG-6**, **CommScope P3 500** or **Custom cable / velocity
factor** on the right. Custom VF must be greater than zero and at most one; an
empty value leaves distances unknown. Cable selection updates the estimate
without rerunning the simulation or changing any samples.

The **Cable Echo Estimate** grid gives context for the distances:

| Field | Meaning |
| --- | --- |
| Velocity factor (VF) | Signal speed in the cable divided by the speed of light. |
| Flat guard time | Available timing interval after roll-off, before useful FFT samples. |
| Extra cable path | Additional distance a delayed copy can travel within that interval. |
| Distance to reflector | One-way distance for an echo that travels out and back. |

The ideal timing budget is `(CP samples − roll-off samples) / sample rate`.
For CP512/RP128, it is 1.875 µs. With VF0.82, this corresponds to about 1512 ft
of **extra path**, or 756 ft of **two-way reflector spacing**. The estimate assumes
one homogeneous cable and zero reserved receiver timing margin. It is not maximum
plant reach, a general distance-to-fault measurement, or guaranteed echo
protection. Actual echoes also depend on topology, strength and receiver behavior.

Applying new accepted inputs invalidates old sample results. The timing view
then uses the accepted current OCD and updates when a new snapshot completes.
Cable VF changes only the distance estimate, not symbol geometry.
Full time-domain I/Q trace inspection remains pending. The
[design and source evidence](../development/features/transmitter-spectrum/design.md#ui-sa-04-symbol-timing-and-cable-echo-budget)
records the PHY derivation and manufacturer VF references.


## Channel Power

Time-domain SA views integrate the fixed occupied channel band independently of
mouse zoom. The readout includes the integration bandwidth; pilot energy, internal
gaps and noise remain in the integral. A transmitter-only preview reports relative
power in dB re one normalized sample unit squared over that whole band. This
differs from the trace's per-Hz density; zero power has no finite dB reading.
Completed-run TX/RX and channel TP views use the run's optional TX electrical
reference to report rms dBmV and a separate band-average dBmV/6 MHz level. FFT-bin
views remain separately labeled bin power. See [channel conditioning](channel-measurements.md#launch-amplifier-attenuator-and-tappoints)
for calibration, noise and saved settings. Plotting capture frequencies does not
perform RF upconversion.


## Saved analyzer settings

| Workbench document | Where to read the settings |
|---|---|
| Downstream schema 1 or 2 | Root `spectrum_analyzer`, beside `sections`. |
| Downstream schema 3 | Decode the JSON string at `contents.workbench`, then read its root `spectrum_analyzer`. |
| Upstream schema 3 or 4 | Read the object at `contents.spectrum_analyzer`. |
| Combined schema 5 | Decode `projects.downstream` and `projects.upstream` separately, then use the matching directional rule above. |

Missing settings select periodic Hann at 30 kHz. Writers may omit the whole setting when it has these defaults. The following snippets show the member at its directional location.

```json
{"spectrum_analyzer":{"window":"hann"}}
```

```json
{"spectrum_analyzer":{"rbw_hz":60000,"window":"kaiser","window_parameters":{"beta":8.6}}}
```

| JSON window | FFT taper |
|---|---|
| `rectangular` | Rectangular (None) |
| `hann` | Hann |
| `hamming` | Hamming |
| `blackman` | Blackman |
| `blackman_harris` | Four-term Blackman-Harris |
| `flat_top` | Five-term Flat Top |
| `nuttall` | Four-term minimum-sidelobe Nuttall (Nuttall4c) |
| `kaiser` | Kaiser |

`rbw_hz` accepts 30000, 60000 or 120000. Only Kaiser accepts a `window_parameters` object. Its finite beta ranges from 0 through 32 and defaults to 8.6 when the object is omitted. Window tags are case-sensitive JSON strings. Unknown names, numeric ordinals, unknown fields, a beta object without a numeric `beta`, and unsupported bandwidths fail validation. A narrower bandwidth may require a longer contiguous recording.

Coherent gain is the mean coefficient and power gain is the mean squared coefficient. ENBW in unpadded bins is power gain divided by squared coherent gain. Multiplying PSD by ENBW in Hz yields bin-centered tone power. Its square root gives tone amplitude. For broadband integration, sum PSD times FFT bin spacing. Zero padding changes the plotted bin spacing independently of the measured noise bandwidth. The separation at which two tones can be resolved also depends on the window’s main-lobe width and their relative levels.
