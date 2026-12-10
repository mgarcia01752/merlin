# MERLIN Channel Estimation (MCE)

[Documentation index](../../README.md)

MCE lets the receiver estimate its own channel correction and decoder reliability
from received pilots. It receives neither the imported CM channel coefficients
nor the simulator's exact noise powers. All estimation and decoding run in Rust.

The downstream workbench shows an **MCE** chip on **CM Receiver** when MCE is
enabled. Follow the arrows from **DS Channel Est.** through **Channel Simulator**
to **CM Receiver**. The simulator still applies the supplied channel response
H. The receiver derives its own estimate from the pilots.

![Downstream workbench with the MCE chip on CM Receiver and DS Channel Est. connected to Channel Simulator](../../images/workbench/mce-workbench-dark.png)

Open **CM Receiver → Configure Receiver**, choose **Pilot-based channel and
noise estimation (MCE)** under **Receiver mode**, then select **Apply**. MCE is
off by default. Apply saves the settings for the next run. Cancel or the title
X discards draft changes. Stop an active simulation before changing its settings.

![Receiver Configuration with MCE selected and MCE averaging set to 16 symbols](../../images/workbench/mce-receiver-configuration-dark.png)

To reproduce the figures, open the [single-capture downstream workbench](../../../examples/workbench/downstream/single/workbench.merlin.json).
Under **Configure WorkBench → Profiles**, select only **Profile 0**. Apply MCE
as shown above, keep the example’s 1 ms duration and noise seed 41, then select
**Start**. Both result windows below show this completed run.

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

The receiver compares continuous pilots observed in both symbols $t-1$ and $t$.
Let $K_t$ be the set of those carrier indices and $N_t$ their count. For each
carrier $k$, the receiver weights the squared change in its channel estimate
by the known pilot reference power $|P_{k,t}|^2$. Before smoothing, the noise
power estimate for symbol $t$ is

$$
\widehat{\sigma}_t^{2} =
\frac{1}{2N_t} \sum_{k \in K_t}
|P_{k,t}|^{2} \left|\widehat{H}_{k,t} - \widehat{H}_{k,t-1}\right|^{2}.
$$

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

### Applied and estimated channel response

After the run, open **CM Receiver → Channel Response / Echo**. Select
**Display → Compare Channel / MCE** for applied and estimated responses side by side. Choose
Gain, Wrapped Phase or Impulse / Echo; each panel labels its own vertical scale.
Impulse plots are band-limited and peak-normalized, not physical echo guarantees.
The **Display** selector offers **Applied Channel (H)** and **MCE Estimate (Ĥ)**.
It selects a graph; enable MCE in Receiver Configuration. Retained legacy
pilot-estimated runs show **Pilot Estimate (Ĥ)** and **Compare Channel / Pilots**.
Labels follow the retained run even when next-run settings change.

![Applied channel gain on the left and the MCE estimate on the right at RX symbol 128](../../images/workbench/mce-response-comparison-dark.png)

At **RX Symbol 128**, the two gain traces follow the same peaks and dips across
the measured band. Read the dB ticks on each panel separately.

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

## Payload QAM before and after MCE

Return to **CM Receiver → Data Profile QAM**. Select **Paired** under
**QAM View** and choose **Profile 0**, **256 QAM**. The left panel shows the
impaired payload cells at the FFT output. The right panel shows those same
carrier and symbol observations after pilot-based correction, before slicing.

![Native QAM Analyzer showing the spread of impaired Profile 0 FFT samples on the left and the corrected 256-QAM constellation on the right](../../images/workbench/receiver-qam-mce-dark.png)

The analyzer displays **2,048 of 65,536 retained cells** from RX symbols 128–144.
For this selection, the TX-reference **average MER** rose from **−3.37 dB** to
**39.34 dB**, and **RMS EVM** fell from **147.46%** to **1.08%**. The tighter
clusters show how closely the received samples align with the transmitted
constellation after MCE.

## Inspecting compensation on a designed channel

Run the downstream workbench with MCE enabled. In **CM Receiver → Channel Response / Echo**, select **Compensation residual (H / Ĥ)** and the retained RX symbol. The gain, phase and group-delay traces use the same physical carrier indices as the applied channel. Unity gain, zero phase and flat delay indicate good diagonal compensation. Excluded carriers and estimates below the numerical inverse floor leave gaps. The selected symbol must have a complete retained estimate and a static applied transfer.

The panel gives the valid-bin count, RMS complex estimation error, residual magnitude and phase errors, and peak-to-peak residual group delay. The deep-null readout identifies the first affected physical bins. A fitted channel also reports its RMS fit error. Compare the same run's Data Profile QAM, FEC Monitor and PRBS-RX results to see the decoder outcome. A delayed echo outside the usable guard can disrupt other symbols even when the diagonal residual looks flat.
