# Open a workbench example

The Windows MSI and Ubuntu DEB install the demos as individual files. Each project
contains its inputs. Choose **File → Open**, follow a path below and press **Start**.

| Demo | Path from the Open dialog |
| --- | --- |
| Downstream with a measured channel | `downstream/single/workbench.merlin.json` |
| Upstream on an ideal channel | `upstream/ideal-25khz/workbench.merlin.json` |
| Both directions in one project | `combined/ds-us-full-workbench.merlin.json` |

Native **File → Open** and individual input-file pickers start in the curated
examples folder. Open a scenario directory and choose `workbench.merlin.json`.
The main **File → Open** filter is **MERLIN Workbenches (*.merlin.json)**.
It hides binary captures and metadata JSON while preserving folder navigation.
The input-block file pickers remain separate.
A single-direction project selects its direction tab automatically. A combined
project loads both tabs.
You can also select that directory's original PNM files in the owning blocks.
Save/Save As keep the operating system's normal destination selection.

| Scenario | Files beside the WB | Default behavior |
| --- | --- | --- |
| `downstream/single` | One modulation profile, one RxMER, one DS channel estimate | Single RxMER input |
| `downstream/multi-rxmer` | One modulation profile, five RxMER files, one DS channel estimate | Average linear residual power |
| `downstream/multi-rxmer-2` | One modulation profile and 132 channel 193 RxMER files; no DS channel estimate | Average residual power; flat/unity channel response |
| [cl-192mhz-8mhz-notch](../../examples/workbench/downstream/cl-192mhz-8mhz-notch/README.md) | Synthetic 4096-QAM profile; notch and flat RxMER JSON; three WBs | 192 MHz, PLC 333 MHz, 8 MHz notch centered at 375 MHz; Profile 3, 10 ms; unity defaults and `cmce.merlin.json` with an adapted channel response |
| `multi-rxmer-dschan` | Reserved documentation only | Varying channel-estimate playback is deferred |

The three capture-based WBs use Profile A/ID 0, a PRBS15 source, independent comparison and
a 1 ms supplied-channel receiver. Example validation uses the same Rust import and
full request preparation as the UI. This does not promise zero errors: the stress
RxMER inputs deliberately increase residual error power. No simulation starts
automatically when a WB is opened.

The `single` and `multi-rxmer` captures share modem `00:ca:00:00:00:01`, channel 34, zero frequency
631.100 MHz, first index 356 and 25 kHz spacing. The 7,480 measurement positions
span 640.000–826.975 MHz and match the selected DPD. Capture epochs differ; the
90,000-second association tolerance is explicit. Synthetic RxMER alternatives
retain the baseline epoch and are not successive measured events. Do not infer
measured time evolution from their filenames or reorder them as capture history.

`multi-rxmer-2` contains the pre-collected channel 193 RxMER series and its
companion modulation profile from PyPNM. The source filename timestamps span
about 61 minutes, including a roughly 46-minute gap. No companion channel
estimate was found: the WB uses a flat/unity supplied response and supplied-channel
receiver correction (unity makes no amplitude/phase change). Average mode combines linear residual power across all
132 captures. Hold/interpolate modes use the configured OFDM-symbol interval;
they do not reproduce the irregular acquisition cadence. Original header capture
times remain unchanged. See the [bundle notes](../../examples/workbench/downstream/multi-rxmer-2/README.md).

The WBs embed exact input bytes with hashes, so copying a WB alone preserves
its configuration. Each bundle also carries original files, provenance and
upstream LICENSE/NOTICE. See the [source inventory](../../examples/workbench/README.md).

![Five compatible RxMER inputs restored from the multi-rxmer WB](../images/workbench/rxmer-capture-configuration-dark.png)

## Experiments in learning order

Open each linked recipe for the complete inputs and steps. Keep the saved
settings for the first run. Record completion, compared bits, errors and
codeword counts before changing one variable. The final two exercises use
the matching source checkout and its fixtures.

| Step and objective | Inputs and action | What to check |
| --- | --- | --- |
| 1. Establish an ideal reference | [25 kHz upstream](../../examples/workbench/upstream/ideal-25khz/README.md) → Start → PRBS-RX | Expect full comparison and zero errors. No RxMER file is needed. |
| 2. Isolate coding | Run the [256-QAM coding loop](qam256-coding-loop.md#run-and-inspect-json) with the seeded inputs. | Compare recovered bits after BCH and LDPC. This exercise omits the RF channel. |
| 3. Add synthetic noise | Open [synthetic RxMER at 25 kHz](../../examples/workbench/upstream/synthetic-rxmer-25khz/README.md) and inspect the configured curve before Start. | Compare receiver MER and iterations with step 1. Retain the synthetic label. |
| 4. Localize an impairment | Compare the flat and [8 MHz notch](../../examples/workbench/downstream/cl-192mhz-8mhz-notch/README.md) workbenches at the same loading. | Check affected carriers and corrected words over the recorded duration. |
| 5. Replay PNM | Load the [single project](../../examples/workbench/downstream/single/README.md) with profile, RxMER and estimate. | Check identities and epochs before interpreting the [recorded inputs](../../examples/measurements/downstream/single-channel/README.md). |
| 6. Inspect delay | Select a bank in the [Pre-Eq replay](../../examples/workbench/upstream/pre-eq-packed-snapshots/README.md). Inspect phase and group delay. | Compare correction with the configured physical response. Preserve missing carriers. |
| 7. Compare downstream profiles | [Run every imported profile](receiver-profile-performance.md#run-every-imported-profile) on the same capture. | Compare post-FEC errors with each profile's own bit count. |
| 8. Compare upstream IUCs | Run the [50 kHz full-width project](../../examples/workbench/upstream/full-width-iuc-performance/README.md) and open Compare IUCs. | Check throughput, duration and decoder outcomes across individual bursts. |
| 9. Embed the experiment | Run both [standalone clients](api/third-party-upstream.md#run-the-supplied-clients) with the recipe, measurements and saved project. | Compare configuration and verification fields using matching input versions. |
| 10. Reproduce the benchmark | Follow [the recorded methodology](validation/README.md#scientific-fec-benchmark) using the original seeds and a separate output directory. | Compare identities and confidence limits. Finite trials cannot certify rare-event BER. |

## Upstream examples

The upstream collection includes `ideal-25khz`, `ideal-50khz`,
`synthetic-rxmer-25khz`, `synthetic-rxmer-50khz` and `basic-mixed-50khz`.
The Basic starter schedules IUC 5 with two frequency overrides and advertises
a separate QPSK IUC 13. [Upstream folders](../../examples/workbench/upstream/README.md)

Open a folder's
`workbench.merlin.json`, check the Upstream configuration, then press Start.
Open PRBS-RX to inspect recovered bits, BER and FEC outcomes. Loading stays idle.

For a scenario with all measurement inputs, use `synthetic-rxmer-25khz` or
`synthetic-rxmer-50khz`. Their UCD, RxMER and Pre-Eq inputs are embedded and
accepted together. Press **Start** to obtain the recovered-source result; merely
opening a file cannot establish successful verification.

Ideal examples intentionally have no RxMER target. Their RxMER stripe is neutral
and reads **Not used**. Accepted input blocks and automatic PRBS-RX comparison
are green before Start, throughout the run and after Stop. Open PRBS-RX for the
actual compared bits, errors and verification outcome. Yellow identifies a required
input that needs attention, and red identifies an error.

The runnable manifest also lists twelve downstream notch companions in addition
to the nine primary projects. These include the flat baseline, supplied-channel
estimate variant and notch-strength comparisons. They retain their saved inputs
and limits; impairment demos can produce decoder errors. A completed simulation
and successful source recovery are separate outcomes.

For measured channel 6 correction playback, open the [six-snapshot Workbench](../../examples/workbench/upstream/pre-eq-packed-snapshots/README.md) or the [multipart SET/ADJUST Workbench](../../examples/workbench/upstream/pre-eq-multipart-ranging/README.md). Both examples use a simulated grant. July’s capture can produce receiver bit errors even when the correct bank is applied.

Click **CM Pre-Eq** before Start. Select an activation on the left (the **Correction bank** dropdown in a narrow window), then select **Metric → Group delay (ns)**. The same chart shows magnitude, phase, real and imaginary coefficients. Scroll to zoom or choose **Full Span**.

**Applied correction** shows the complete normalized bank. **Source input** shows the snapshot or the selected SET/ADJUST command before composition. Missing or excluded bins interrupt the curve. **Details** identifies the bank, base, corresponding probe and measured-source SHA-256. For a multipart command it also shows how many messages were captured.

## Exercise the upstream blocks

For the full input walkthrough, open
[synthetic-rxmer-25khz/workbench.merlin.json](../../examples/workbench/upstream/synthetic-rxmer-25khz/workbench.merlin.json)
using **File → Open**. For a source checkout, the “Open a complete upstream
example on the VM” command in `docs/development/commands.md` launches the
checkout's executable with this exact project.

1. After Open, check that Upstream is selected, the configuration/input blocks
   are green and Start is enabled. PRBS-RX shows that automatic comparison is enabled.
2. Click UCD, IUC, MAP, PRBS-TX, Channel Simulator and CMTS Receiver to inspect
   the accepted settings. Close or Cancel leaves the example unchanged.
   Measured-plan settings are read-only where the backend requires reloading
   the whole plan; the ideal projects provide the synthetic scalar editors.
3. Open **RxMER** to see the embedded channel input before Start. For a separate
   file use **RxMER → Inspect File…**. UCD and CM Pre-Eq retain **View Capture**.
4. Press **Start** and wait for **Upstream Completed**. Open **PRBS-RX**:
   full reference recovery must be Verified, with zero unverified bits and
   zero bit errors. The green stripe indicates that automatic comparison is
   enabled. The dialog shows the measured outcome.
5. In **CM Transmitter**, inspect the retained QAM, spectrum and resource grid.
   Open **CMTS Receiver → FEC Monitor** for decoded words or **LLR** for
   soft-bit observations. **PRBS-RX → Inspect FEC / LLR** opens the same instrument.

Repeat with the 50 kHz project to exercise the other numerology. Yellow
configuration blocks or a disabled Start after a successful Open are not an
expected state for these saved examples. Check the visible loading error and
which executable was launched; do not substitute green indicators for missing
accepted configuration. See [upstream controls](upstream-workbench.md) for
editing, capture inspection and instrument limits.

![Synthetic 25 kHz upstream workbench after Start, with PRBS-RX showing complete recovery and zero bit errors](../images/workbench/upstream-example-verification-dark.png)

## Expected results with the saved settings

The saved seeds, observation durations and decoder limits are reproducible.
The original 21 saved workbenches were exercised with these observed outcomes for their saved
profiles. A stress example remains a working simulation when its decoder rejects
corrupted codewords. Inspect PRBS-RX and FEC rather than inferring recovery from
configuration readiness.

| Scenario | Saved profiles | Expected source/FEC result |
| --- | --- | --- |
| Downstream `single` | 0, 1, 2, 3 | Zero bit errors and uncorrectable codewords. |
| Downstream `multi-rxmer` | 0, 1, 2, 3 | Profile 0 recovers cleanly. Deliberate low-RxMER stress produces errors and uncorrectable codewords for profiles 1–3. |
| Downstream `multi-rxmer-2` | 0, 3, 4 | Zero bit errors and uncorrectable codewords. |
| Notch `workbench`, `baseline`, `cmce` and `cl-unity-notch-*db` companions | 3 | Zero bit errors and uncorrectable codewords for these saved settings. |
| Notch `wb-sim-1` and `user-materialized` | 3 | 6,653 bit errors and 53 uncorrectable codewords. |
| Notch `user-cl-notch` | 3 | 903 bit errors and 4 uncorrectable codewords. |
| All five upstream projects | Their saved IUC/grant | Complete independent source recovery with zero bit errors. |

These results describe the saved simulations, not field performance or a
universal impairment threshold. All downstream runs complete with no unfinished
generated payloads. Exact file identities, counters and executed checks are
recorded in the source checkout under
`docs/development/features/workbench-examples/scenario-acceptance.json` and
`docs/development/features/simplified-ofdma/compatibility.md`. The
[distributed manifest](../../examples/workbench/manifest.json) identifies the
saved projects in both source and desktop installations.

Ideal projects use the accepted synthetic channel. Measured-plan projects use
authored synthetic CMTS RxMER, UCD and admitted Pre-Eq data, retaining complete
original bytes and their association/probe context. Correction C, physical
channel H and effective C×H remain distinct. These are not field captures or
external interoperability evidence. A future real capture parser does not
change that provenance.

Companion source documents, loose binary captures, provenance hashes and notices
are included beside each upstream project. Run and instrument budgets are finite;
no device/network access or Python process is required by Qt. See the
[upstream workbench guide](upstream-workbench.md) for controls and observations.
The saved observation budget retains six test points, with one complete
numerology FFT per tap: 24,576 aggregate points at 25 kHz or 12,288 at 50 kHz.
QAM, TX/RX spectrum, response, resource-grid and FEC views use actual retained
results. This observation setting leaves source bits, channel parameters and
decoder outcomes unchanged.

## Development and installed paths

Development builds find `examples/workbench/` relative to the executable's
marked source checkout, independently of the shell's working directory.
The former top-level `examples/workbench.merlin.json` is now
`downstream/single/workbench.merlin.json`. The common examples root is unchanged.

File → Open and Configure WorkBench → Open Existing both start at the common
examples folder. The default Windows MSI location is
`C:\Program Files\MERLIN\files\examples\workbench`. A custom installation uses
the same folder beneath the selected install directory. Use Save As to choose
a writable folder for your own copy.

The Ubuntu desktop DEB places these examples under
`/usr/lib/merlin/files/examples/workbench`. The native Open dialog searches the
following layouts:

| Application layout | Examples root |
| --- | --- |
| Linux shared resources | `../share/merlin/examples/workbench` relative to the executable directory |
| Portable Windows/Linux | `files/examples/workbench` beside the executable |
| macOS bundle | `Contents/Resources/examples/workbench` |

When the example resources are unavailable, native Open starts in the OS file
picker's default location. For the Ubuntu installation and launcher, see the
[desktop installation guide](install/ubuntu-desktop.md).

![Native Open chooser at the downstream and upstream example folders](../images/workbench/open-examples-native-dark.png)

## CLI requests versus workbench files

Use `workbench.merlin.json` for a ready-configured UI session. The standalone CLI
and source checkout include `examples/cli/README.md` for running requests with
`ofdm-fec`. [Shared measurements](../../examples/measurements/README.md) contain
capture inputs/provenance used by imports and tests. See the
[examples index](../../examples/README.md) for each folder's purpose.

See [Send an exact payload](simulation/execution-control.md) for the two 1,500-byte workbench companions.
