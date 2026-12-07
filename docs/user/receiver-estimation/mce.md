# MERLIN Channel Estimation (MCE)

[Documentation index](../../README.md)

MCE lets the receiver estimate its own channel correction and decoder reliability
from received pilots. It receives neither the imported CM channel coefficients
nor the simulator's exact noise powers. All estimation and decoding run in Rust.

Open **Receiver → Configure Receiver** and select **Pilot-based channel and
noise estimation (MCE)** under **Receiver mode**, then select **Apply**. MCE is
**Off by default**. The small **MCE** chip appears on the
main Receiver block when enabled; the block and centered heading keep their
existing layout. Cancel and the title X discard draft changes. Settings persist
with the workbench and take effect on the next run; Apply is disabled while a
simulation is active. Stop the current run before changing accepted settings.

With MCE enabled, the direct DS Channel Est. connection into Receiver is hidden.
The connection to Channel Simulator remains: supplied H still impairs the signal.
The signal connection from Channel Simulator to Receiver stays visible.

![Actual Receiver Configuration with MCE enabled](../../images/workbench/mce-receiver-configuration-dark.png)

The [receiver-mode comparison](modes.md) describes all three choices together.
Both pilot-based modes estimate channel correction from received pilots. The
additional MCE function estimates decoder noise confidence; the channel-only
mode still uses simulator-calibrated noise information. Selecting **Supplied CM
channel estimate** restores known-response correction; absent a CM estimate,
the CM response defaults to flat/unity. Added channel effects remain separate. Switching modes does not change which
CM response impairs the signal. Opening and cancelling leaves the mode unchanged.

```mermaid
flowchart LR
    H["CM response H"] --> CHANNEL["Impair transmitted signal"]
    TX["Transmitter waveform"] --> CHANNEL --> RX["Received samples"]
    RX --> FFT["Known framing and FFT"] --> PILOTS["Independent pilot references"]
    PILOTS --> ESTIMATE["Estimate H-hat and received-only reliability"]
    FFT --> EQ["Correct with 1/H-hat"]
    ESTIMATE --> EQ --> DECODE["PLC / NCP / payload FEC"]
    H -. "diagnostic comparison only" .-> COMPARE["Applied H versus H-hat"]
    ESTIMATE -. "diagnostic comparison only" .-> COMPARE
```

## Training, tracking and elapsed time

The existing pilot estimator uses continuous and scattered pilots. Initial
estimates interpolate available observations; after **128 OFDM symbols** it marks
the full-pattern history ready. The run status shows **MCE Training** and then
**MCE Tracking**. Tracking means sufficient history, not guaranteed accuracy.

Training is part of acquisition, not an automatic extra 128 symbols added after
the reference run's acquisition. For a 45 µs symbol, 128 periods span 5.76 ms of
simulated signal. Estimation and possible additional decoding work can increase
wall-clock runtime. Simulated duration and elapsed processing time remain distinct.

Known symbol timing, sample rate and bootstrap pilot/layout assumptions remain
explicit. MCE is **pilot-assisted**, not arbitrary blind RF acquisition. Existing
bounded timing/CFO search APIs are separate from the production run's known timing.

## Decoder reliability

The receiver compares each continuous pilot with its previous-symbol observation.
For known pilot reference P and independently received pilot estimates:

\[
\widehat\sigma^2=\operatorname{mean}\left(
\tfrac12 |P|^2 |\widehat H_{k,t}-\widehat H_{k,t-1}|^2\right).
\]

For a static channel and independent white noise this estimates raw complex-bin
noise power. Channel motion and other residuals also contribute; it is a noise
proxy, not a calibrated RF measurement or complete posterior uncertainty model.
It does not use the residual of a pilot against its own current fit as accuracy
evidence. The MCE Averaging setting controls exponential smoothing over 1–128
symbols, default 16. Rust/CLI requests also expose a numerical variance floor,
default 1e-8, independent of the simulated channel noise.

The raw proxy is scaled by the actual estimated inverse-gain power for LLR input.
Very small/nonfinite estimates, inadequate continuous pilots or excessive correction
fail explicitly. The receiver never silently switches to supplied H.

## Inspecting results

### Payload QAM before and after MCE

Open **CM Receiver → Data Profile QAM**, select **Paired** under **QAM View**,
and choose the run profile and modulation order. Each dot on the left is an
impaired payload cell at the receiver FFT output. The right panel shows the
same physical carrier and OFDM symbol after correction with the pilot-derived
channel estimate, before the receiver makes a symbol decision.

![Paired downstream 256-QAM observations on identical axes. The impaired FFT samples on the left spread around the symbol positions. After MCE the same samples cluster on the constellation grid.](../../images/mce-payload-qam.png)

The plot uses 512 matched Profile 0 cells from OFDM symbols 128–136 of the
[downstream MCE example](../../../examples/cli/channel-mce.json). At 50 kHz
spacing, the channel adds an eight-sample echo and seeded white noise. Both
panels use the same normalized I/Q scale. The sample occupies 223 of the 256
possible symbol positions. The complete run independently compared 1,110,096
payload bits and found zero bit errors. To reproduce the observations, run the
[CLI example](../channel-runner/cli.md) and inspect
`before_equalization` and `after_equalization` in `constellation.pairs`.
The [receiver workbench guide](../receiver-workbench.md) shows the paired
view in the desktop analyzer.

### Applied and estimated channel response

Run the workbench, then open **Receiver → Channel Response / Echo**. Select
**Display → Compare Channel / MCE** for applied and estimated responses side by side. Choose
Gain, Wrapped Phase or Impulse / Echo; each panel labels its own vertical scale.
Impulse plots are band-limited and peak-normalized, not physical echo guarantees.
The **Display** selector offers **Applied Channel (H)** and **MCE Estimate (Ĥ)**.
It selects a graph; enable MCE in Receiver Configuration. Retained legacy
pilot-estimated runs show **Pilot Estimate (Ĥ)** and **Compare Channel / Pilots**.
Labels follow the retained run even when next-run settings change.

The scalar MCE status reports its received-pilot raw noise proxy. QAM shows actual
TX-reference MER; FEC Monitor shows TotalCW, CCW and UFEC. High MER alone is not
proof of successful payload recovery.

[Echo / Delay](../impairments/waveform-filter.md) independently chooses the
existing per-subcarrier response or a continuous filter. MCE does not change the
applied response, channel model, seed or noise realization. Echoes beyond the
usable guard can cause interference that one-tap equalization cannot remove.

## Rust and CLI

Use `receiver_mode: "merlin_estimated"` and optional `mce` settings with
`minimum_variance` and `averaging_symbols`. Omitted mode retains supplied-channel
reference behavior. Shared Rust settings/results expose the same algorithms;
`ChannelRun::receiver_reliability()` borrows the latest summary, and job results
include `receiver_reliability`. The API has no Qt/Python dependencies; future
Python bindings will call Rust rather than reimplement estimation.

See [pilot observations](pilots.md), [interpolation](interpolation.md),
[terminology](../terminology.md) and [implementation record](../../development/features/independent-channel-estimation/design.md).

## Sources and engineering choices

The pilot inputs follow **CM-SP-PHYv3.1-I20-230419**:

| Source | What it establishes |
| --- | --- |
| §7.5.15 and §7.5.15.1, PDF page 164; §7.5.15.1.2, PDF pages 166–167 | Known downstream pilots, scattered-pilot channel-estimation purpose and the 128-symbol repeating patterns. |
| §7.5.15.3, PDF page 171, Figure 84 | Pilot BPSK sequence and reference signs. |
| §7.5.15.4, PDF page 171 | Pilot amplitude boost relative to other subcarriers. |

These passages were checked in the pinned [downstream PHY text extraction](../../../skills/docsis-phy-3-1-i20/references/sections/07-5-downstream-transmit-and-receive.md).
No new rendered-PDF verification is claimed. The existing [pilot guide](../pilot-signals.md)
records generator implementation and normalization.

The estimator uses standard signal-processing algebra: for one known nonzero
pilot in the diagonal model, Y = HP + noise gives the least-squares estimate
H-hat = Y/P. MERLIN's bounded history, phase-slope removal, interpolation, temporal
pilot-difference noise proxy, smoothing and numerical floors are engineering
choices. DOCSIS does not prescribe this particular complete receiver algorithm.
No paper or external receiver implementation is claimed as the source of these
new policies. Their evidence is analytic tests and actual waveform/FEC tests;
closed-loop success alone is not external interoperability validation.
