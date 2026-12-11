# Upstream OFDMA workbench

Select **Upstream** to use the **CMTS Receiver ← Channel Simulator ←
CM Transmitter** diagram. Samples flow from right to left, from the cable modem
to the CMTS. The separate CMTS Configuration group supplies control
information; it is not the source of upstream payload samples. Its visible
control route connects to CMTS Receiver. Matching transmitter and receiver
settings are validated in Rust. The canvas uses the same outer spacing
and block, group and solid-arrow style as Downstream. Configuration connects
directly from the junction inside its group to the receiver; the line does not
loop underneath it. Scientific reference-plane notes appear in the stage windows
rather than on the startup canvas. Narrow windows retain a scrollable diagram.
Click a block,
or focus it and press Enter or Space, to open its window. Escape, Cancel and X
close an editor without applying its changes.

## Inspect an IUC’s pilot pattern

Open **Configure → Pilot pattern**, or select an IUC under **Burst profiles** and choose **Pilot pattern**. Start is unnecessary. **Configured** shows one frame of the viewed profile, including an advertised IUC with no grant. **Scheduled** opens the actual base-grant allocation for the scheduled IUC. The frame selector identifies the frame within that grant.

The whole channel and all symbols appear on the left. The right panel shows every cell of the selected minislot as a square. Both panels, the legend and the inspection text fit the workbench window. Click a carrier on the left or enter a minislot number to change the detail while keeping the channel in view. If the carrier lies in a hole, the right panel shows that carrier alone.

Try the [mixed 50 kHz workbench](../../examples/workbench/upstream/basic-mixed-50khz/workbench.merlin.json). Select IUC 5, then IUC 13. Only the inspection changes. **Fit allocation** spans the profile or grant including intervening holes. **Fit channel** and **Reset** restore the full physical FFT. Hover or click an exact square for its role, original coordinates, group, pattern and grant identity.

Known pilots carry a reference. Complementary pilots carry data at reduced loading. The legend also distinguishes ordinary data, zero loading, excluded, unused and unallocated positions. These are planner assignments.

To compare edge and body minislots across all 14 ordinary data patterns, see the [pilot pattern diagrams and worked MULPI IUC 5 example](upstream/pilot-patterns.md).

## Inspect the transmitted IUC

After a run, open **CMTS Receiver → IUC Performance**. The header identifies the IUC that transmitted, its grant coverage and the receiver’s observation duration. The plot shows how receiver MER varies across the scheduled band. Select **Full FFT** to see unused and excluded carriers, or **Decoder details** to inspect LDPC and source recovery. A completed run with decoding errors and a stopped run with usable observations are both available. Reopening a saved workbench requires a fresh run. See [how to read IUC Performance](upstream/recovery.md#read-iuc-performance).

## Load a configuration

To open a saved workbench on either empty tab, choose **Configure WorkBench → Open Existing…**, then select a file such as the [mixed 50 kHz workbench](../../examples/workbench/upstream/basic-mixed-50khz/workbench.merlin.json). **File → Open** also works from either tab. MERLIN reads the file to select the direction and prompts before replacing unsaved changes in the target workbench.

For guided setup, select **Create New → Upstream CMTS Wizard**. An active upstream Workbench opens its configuration workspace directly. See the [seven-page workflow](upstream/configuration.md#upstream-cmts-wizard).

To start from a configuration, choose **Configure WorkBench → Create New**. On an active upstream workbench, **Configure WorkBench** opens the channel overview directly. **UCD / OFDMA Configuration**,
**IUC / Burst Profiles** and **MAP / Grants** also open the upstream configuration
workspace. Choose **Load configuration…** to open a Basic recipe, an existing
canonical configuration or a measured experiment. For a first run, use
the [mixed 50 kHz Basic recipe](../../examples/workbench/upstream/basic-mixed-50khz/basic.json).
The overview shows the accepted center bounds and physical edges, spacing,
prefix, rolloff, frame length, grant count and the CM correction and channel inputs.

**Inspect IUC** shows an advertised profile. Inspecting or validating a choice
leaves the scheduled grant and the accepted project intact. With Basic input,
choose **Validate** and then **Apply** to schedule that IUC. An explicit CM
assignment in the recipe constrains this selection. An omitted assignment follows
the selected IUC. Press **Start** on the Workbench when ready.

Select **Advanced** for the numeric editors, source digest and paged canonical JSON.
An Advanced edit can change the canonical document, the effective settings, or
both. The workspace identifies those changes. Applying the Basic recipe again
restores its generated settings. Schema-4 Save/Open keeps the exact input recipe,
the generated base, the accepted canonical document and the effective policies.

Choose a MERLIN upstream configuration JSON document, such as the
[50 kHz example](../../examples/workbench/upstream/ideal-50khz/configuration.json). The native file picker
can be cancelled without changing the current editor. Loading validates the
selected document before replacing the accepted upstream configuration. Invalid
input leaves the previous configuration available. A successful load reopens
the same section with its newly accepted values.

Before a document is loaded, the editors show an explicit missing-configuration
message. They do not invent a complete channel.

The same action loads a complete [measured experiment](upstream/measurements.md),
including its explicit UCD, RxMER, Pre-Eq associations and replay context. The
[50 kHz measured example](../../examples/measurements/upstream/measured/capture-driven.json)
and [25 kHz example](../../examples/measurements/upstream/measured/capture-driven-25khz.json)
use constructed captures, not field measurements. The backend validates the full
plan before accepting it. Captured settings are read-only in the scalar editors;
edit the complete plan and reload it to change those settings. Loading a synthetic
configuration explicitly restores its applicable editors.

## Inspect the UCD frequency plan

Open **Frequency plan** or the **UCD / OFDMA Configuration** block. The narrow
strip shows the full FFT. The larger strip shows the visible carrier range.
The legend identifies fixed FFT guards, exclusions, unused carriers and eligible
carriers from the accepted configuration. Select a carrier to read its original
index, source and center frequency. Inputs with unknown RF alignment retain
their original indices. Use **Zoom in**, **Zoom out**, **Pan left**, **Pan right**
or **Full FFT** to change the view. Inspecting a carrier leaves the grant intact.

## Inspect burst profiles

Open **Burst profiles** or **IUC / Burst Profiles**. Choose an advertised IUC
to inspect its ordered modulation groups and pilot-pattern identifiers. Select
a group to see its original minislot extent and physical spans. Holes split the
colored band even when they fall within one logical group. Basic profiles retain
their original defaults and overrides when the effective configuration still
matches those settings. Canonical and measured profiles may have only their
effective group values. A zero-loaded group is a valid part of the allocation.

For the scheduled IUC, open the resource grid to inspect the configured allocation
plan for known pilots, complementary pilots and data, including the original coded
loading of each cell. Other IUCs remain available for profile inspection.

## Inspect the synthetic MAP grant

Choose **Grant map** or the **MAP / Grants** block to see the whole planned run.
Each row shows an advertised IUC and its grant count. In the ideal 50 kHz
example, applying **1 MiB** schedules 4,246 grants on IUC 5. IUC 13 is
advertised and receives zero grants. Choose **Inspect profile** on its row
to see its modulation and pilots. To transmit using IUC 13 in that example,
open **Simulation Setup** next to Start, check only **IUC 13**
and select **Apply**. The scheduler uses one selected IUC for each run.
Previewing a payload amount leaves the map on the last applied settings.

The [50 kHz full-width master](../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json) has a different allocation. Its 1 MiB schedule assigns 81 grants to IUC 9. IUCs 10 through 13 remain available for inspection.

![Full-width 50 kHz master showing 81 planned grants on IUC 9](../images/workbench/upstream-grant-schedule-dark.png)

Choose **Inspect base-grant cells** to see the repeated layout on the CM transmit
side. **Back to whole schedule** returns to all IUCs. Read the frame symbol across
the chart and the original physical carrier up the chart. Select a cell to
inspect its original role, sample timing and bit loading. The UCD overlay
identifies source exclusions and unused bands independently of a cell’s grant
role. Use the frame selector and plot controls to inspect a bounded window.

The role counts describe the visible window. Frame and base-grant coded-bit
capacities describe the entire frame and grant. The session's grant repetitions
repeat the experiment. They do not add frame indices to the base grant.
One reproducible check in the [ideal 25 kHz project](../../examples/workbench/upstream/ideal-25khz/workbench.merlin.json)
is relative frame 1, symbol 3, carrier 256. Its complementary pilot carries
one coded bit. The complete two-frame grant has 5,116 coded bits.

## Save, reopen and close

Use **File → Save** or **Save As** while the Upstream tab is selected. The first
Save asks for a native destination; later Save uses that upstream destination.
Downstream keeps its separate file. The saved project includes accepted current
configuration, runtime options, receiver observations and complete measured-plan
inputs, with original source bytes and provenance preserved. Drafts and previous
run results are not saved. A blank New upstream project needs a configuration
before Save becomes available.

**File → Open** detects the saved direction before asking about unsaved changes
to that project. Save, Discard and Cancel apply to the target, independent of the
selected tab. Opening a valid upstream project selects Upstream after adoption;
failed or cancelled operations preserve both accepted projects and destinations.
Closing resolves both projects' unsaved changes before shutting down; cancelling
the second prompt leaves the first project available too. See the shared
[file guide](workbench.md#workbench-configuration-files).

## View the project's RxMER

Open a measured upstream project and select **RxMER** on the canvas. The chart opens before Start. It shows the effective channel input at the selected grant symbol. Select an associated source to inspect its individual curve. Wheel zoom, drag a range or choose **Full Span** to restore the chart. The physical frequency axis uses the admitted OFDMA grid. An ideal project with no RxMER shows an empty state. To inspect actual received MER after a run, open **CMTS Receiver → IUC Performance**.

The [full-width workbenches](../../examples/workbench/upstream/full-width-iuc-performance/README.md) include an embedded 32 dB CMTS reference with a −4 dB tilt. Open any one to inspect the input without selecting a binary file.

![Accepted full-width CMTS RxMER before Start](../images/workbench/upstream-rxmer-input-dark.png)

Open **RxMER Designer** to edit the selected input. The chart compares the loaded and designed values as you edit. **Apply** adopts the edited source. If the project has no RxMER, the initial flat curve spans the effective CMTS UCD channel. The [Designer guide](upstream/synthetic-rxmer.md#upstream-rxmer-designer) shows the initial and edited curves.

Choose **Export PNM Binary** in this viewer to save the complete accepted source and its provenance sidecar. Select a source first when several are associated. See [exporting the configured RxMER](upstream/synthetic-rxmer.md#export-the-configured-measurement-from-a-workbench).

## Inspect original captures

Choose **RxMER → Inspect File…**, or open **UCD / OFDMA Configuration** or **CM Pre-Eq** and choose **View Capture**.
Choose **Load Capture** to inspect that family's binary capture or lossless
capture-source JSON. Inspection-only JSON exports are not original captures.
Cancel leaves the previous view intact; rejected input shows its diagnostic and
preserves the previous source and page.

The viewer distinguishes the original binary and delivered file hashes and byte
counts. Metadata retains the original identifiers, timestamp, raw flags and grid.
Pages contain up to 64 source records: UCD offsets and octets, RxMER physical
subcarriers and unavailable readings, or Pre-Eq physical subcarriers and complex
coefficients. Applied C and last-update operands remain separately labelled.

Inspection does not apply or associate the capture, configure a channel, or make
Start ready. Use **Load Measured Plan** to admit a complete experiment. The backend
requires explicit association and supported model combinations; measured RxMER
currently requires unity physical H and unity effective C. A last-update Pre-Eq
operand needs its explicit operation, base and probe context.

![Original applied CM Pre-Eq capture from the 25 kHz measured example](../images/workbench/upstream-inputs-dark.png)

## Edit accepted settings

The following blocks open editors containing the values admitted from the loaded
configuration:

| Block | Editable settings |
| --- | --- |
| UCD / OFDMA Configuration | Execution preset above the parameter grid. Choose prefix, rolloff or spacing in a Value cell. Enter carrier-zero frequency in Hz and frame length in symbols. |
| IUC / Burst Profiles | Existing data IUC selection and each source burst group's modulation and pilot settings. |
| MAP / Grants | Synthetic grant identity, timing, frame count and existing physical minislot selection. |
| PRBS-TX | PRBS15 source seed. The CM Transmitter window also links to this editor. |
| Channel Simulator | Supported native channel delay, noise, phase, frequency offset and seed fields. |
| CMTS Receiver | Open the receiver signal path. **Configure Receiver…** edits the pilot estimator, reference variance and LDPC iteration limit. |
| CM Pre-Eq | Initial bank identity when an explicit synthetic correction plan exists. |

Each **Interval Usage Code (IUC)** identifies a burst profile. Within that profile,
one group describes consecutive minislots with the same modulation index and
pilot pattern. The grid numbers groups from 1 in source order, as in the graphical
profile viewer. **IUC 5 · Group 1** is the first group of IUC 5. An **Additional
minislots** value of 9 covers the first minislot plus nine more, for ten in total.
The Basic overview uses the same parameter and unit columns.

Settings are limited to the backend's supported modes. The complete loaded source
structure is preserved, including fields outside these editors. Complex channel
and Pre-Eq coefficient banks, events and probe plans remain in that source;
the scalar editors do not replace them. Without an explicit Pre-Eq plan, the
window identifies native unity correction rather than manufacturing a bank.

**Apply** submits changed values for Rust validation. The window stays open while
the candidate is prepared and closes only when it has been accepted. On rejection,
the original diagnostic remains visible and the accepted settings stay intact.
Reopening displays accepted values. **Cancel**, Escape or X discards local edits;
cancelling a pending edit cannot stop another simulation or import.

Configuration inspection does not advance the source or produce a waveform.
A green configuration block indicates accepted settings; it does not establish
received data or a successful simulation. Missing observations remain unavailable.
An ideal channel's optional RxMER input is neutral and labelled **Not used**.
An accepted synthetic or measured RxMER target is green. PRBS-RX turns green
when the accepted session enables automatic independent comparison. The stripes
stay steady through execution, pause and completion. Open PRBS-RX for actual recovery. For a fully populated saved scenario,
use the [synthetic measured-RxMER examples](workbench-examples.md#upstream-examples).
CM Pre-Eq is transmit correction **C**, the physical channel is **H**, and their
combined response is **C×H**. A CM Pre-Eq capture is not a CMTS channel estimate.

The ideal 25 kHz saved example is ready to Start with its optional RxMER unused.

![Upstream 25 kHz ready with automatic PRBS-RX comparison and optional RxMER unused](../images/workbench/upstream-example-ideal-ready-dark.png)

![Accepted receiver configuration in the native dark workbench](../images/workbench/upstream-configuration-dark.png)

## Run and inspect results

After accepting a configuration, click **Start**. Preparation and simulation run
in the background. The first status line shows completed grants. The next line starts
with **Emitted samples**, the count of complex I/Q waveform samples the CM has
sent into the channel. **Compared bits** counts the payload bits checked against
the source. **Elapsed HH:MM:SS** shows active backend time and excludes acknowledged
pauses. The counts remain visible during pause and clear when the run ends. Open
**Plan / progress** or **PRBS-RX** to inspect the retained result.

The complete synthetic measured-RxMER 25 kHz example keeps its green input and
automatic comparison readiness indicators after the run.

![Complete upstream synthetic measured example after execution](../images/workbench/upstream-example-completed-dark.png)

Open **PRBS-RX / Recovered Data** to confirm independent recovery. This saved
example compares all 4,216 source bits with zero errors.

![Actual upstream PRBS-RX verification with complete source coverage](../images/workbench/upstream-example-verification-dark.png)

**Pause** requests a safe pause; the button changes to **Resume** after the worker
acknowledges it. **Stop** requests cooperative cancellation. The application slot
stays occupied until the worker actually finishes, including while paused or
cancelling. Completed scientific work remains in the resulting partial report.
Switching tabs cannot redirect those controls to another direction.

Open **PRBS-RX** for the verification summary and charts. Choose **Report details…**
beside **Close** to inspect the run identity, lifecycle, planned,
generated and compared bits, unverified generated bits, BER, grant coverage and
completed/pending codewords. Decoder convergence, parity, shortening and fill
outcomes remain separate from independent source comparison. **Completed** means
the scheduled work ended normally; **Verified** requires the backend's complete
source/FEC/fill/coverage acceptance. With no comparison, BER is **Unavailable**.
Nonzero BER uses scientific notation; exact zero is shown as `0`. The report also
shows the original continuous PRBS15 source seed. Use **Inspect FEC / LLR** from
CMTS Receiver or PRBS-RX for [actual decoder/soft observations](upstream/instruments.md#ldpc-and-soft-observations).

A cancelled or timed-out report can contain useful completed work without full
recovery. Failure context remains visible when supplied by the backend. While a
new run is being prepared or executed, an older report is labelled **Retained
previous report** with its original run identity. It is replaced only by a new
accepted report. Configuration changes invalidate results tied to the old settings.

![Cancelled upstream run showing compared and unverified generated bits](../images/workbench/upstream-prbs-partial-light.png)

The **PRBS-TX** seed grid matches downstream. Its value comes from the loaded
upstream configuration, including read-only measured inputs. The recovered-data
panel shows **Automatic comparison**. Its first chart covers all generated bits
in the batch. The error chart identifies each displayed grant by its original
ID. [Shared PRBS-TX controls](source-input.md)

## Inspect configured resources

Open **CM Transmitter**, then **Resource Grid**. This passive view reads the
accepted transmit allocation through the public Rust API; it does not start a
simulation or show received samples. The horizontal axis is the original frame
symbol; the vertical axis is the original physical carrier index.

Use **Zoom In**, **Zoom Out**, the arrow buttons, drag or the mouse wheel to
request another rectangle of at most 4096 cells, the Qt presentation policy.
The public backend supports a separate, larger query ceiling. **Full Carriers** restores the original FFT
carrier span within the same cell budget. **Frame** selects a relative frame of
the configured grant. The grant selector identifies that one configured base
grant; it does not invent later grants from an execution batch.

Select a cell to inspect its exact backend metadata, including its role, original
minislot, loading, sample timing and nullable visit/bit offsets. The legend keeps
data, complementary, known pilot, zero-loaded, excluded and unallocated positions
distinct. Metadata and counts describe the selected rectangle; full-frame/grant
capacity remains separately reported. Positions precede transmit correction C,
physical H and received C×H. See the [resource-grid guide](upstream/resource-grid.md)
for these reference planes and coordinate definitions.

Queries run away from the GUI thread. Controls wait for an accepted response;
busy, stale, rejected or unavailable data never appears as a new valid grid.
Changing configuration invalidates the old view. Switching tabs preserves the
current observation and cell inspection without advancing source or run state.

![Native configured upstream resource grid](../images/workbench/upstream-resource-grid-dark.png)

## Inspect scientific observations

### CM transmitter signal path

Open **CM Transmitter** to follow the eight OFDMA transmit stages from PRBS15
grant packing through upstream LDPC, randomization, mapping, resource placement,
CM Pre-Eq, IFFT and final burst assembly. Select a stage for its description
and instrument or configuration action. **Resource Grid** opens the configured
allocation before a run. After Start finishes, **QAM · TX Grid** opens retained
physical cells before CM correction. Select **CM Pre-Eq** to inspect the cells
after C. **Spectrum · TX Output** opens the assembled waveform entering the
channel. The useful-IFFT spectrum requires its own retained sample window.

The source card counts whole-run generated bits. The LDPC card gives the planned
word count. The randomizer and mapper have no raw bit or label capture. The
graph cards show retained samples. **No capture** means the reported plane has
insufficient history. Completed and partial runs preserve these distinctions.

![CM Transmitter Workbench after a 25 kHz run](../images/workbench/upstream-cm-transmitter-dark.png)

### CMTS receiver signal path

Open **CMTS Receiver** before a run to inspect the stage order or choose **Configure Receiver…**.
Read the receiver path from right to left, starting at **RX input** and ending at **Verify source**. Select a stage for its description. After a run its observation card opens the corresponding instrument. The left arrow advances to the next processing stage and the right arrow moves back. Opening an instrument reads the retained run.

| Receiver stage | What you can inspect |
| --- | --- |
| RX Waveform / Burst Input | **RX Spectrum** shows linear power density from a contiguous received sample window. With tuning information the frequency axis is in physical MHz. Scroll to zoom or press Home to restore the full FFT span. |
| Burst Framing / Timing | **Configure Receiver…** opens setup. This receiver uses configured burst timing and has no blind-acquisition trace. |
| FFT | **Inspect FFT Bins** shows the raw I/Q of retained visits, with carrier, symbol and role. Unvisited or excluded carriers have no observed sample. |
| Pilot Channel Estimation | **Pilot Estimate** opens the received estimate of the effective channel. Select magnitude or phase and a retained frame. Gaps identify missing values. |
| Equalization | **RX QAM** shows the received equalized data and the normalized reference for the selected modulation. The pairing mode compares observations retained at matching coordinates. |
| Resource Demap / Deinterleave | **Grant Map** shows the configured resource assignment. No separate inverse-order observation is retained. |
| Soft Demap / LLR | **Inspect LLR** opens the retained demapper values. Select a decoder-input word in the FEC instrument to inspect its input after inverse randomization. |
| LDPC Decoding | **FEC Monitor** shows decoder decisions and iterations. **IUC Performance** lists TotalCW, CleanCW, CCW and UFEC for the transmitted IUC. |
| Data Recovery / Verification | **PRBS-RX** shows independent source comparison, the compared-bit denominator and BER. Stopped runs retain the completed portion. |

A stage can have a valid run and still lack a retained observation. The workbench identifies the missing plane. The spectrum uses simulated normalized units. Absolute cable levels require a calibration reference.

![Upstream CMTS receiver after a 50 kHz IUC 13 run](../images/workbench/upstream-cmts-receiver-dark.png)

### Other upstream instruments

**Inspect Response** in Channel Simulator and CM Pre-Eq, and **Pilot Estimate** in CMTS Receiver, separate
configured H/C/C×H from actual received estimates. **RxMER → Inspect File…** also
plots original dB/null readings on their physical-carrier grid. See the
[upstream instruments guide](upstream/instruments.md) for controls, units, retention
and unavailable states.

## Direction isolation

Switching tabs preserves each direction's accepted settings. One simulation may
run across the application, including a paused simulation. Return to its direction
to control it. **File → Save As** writes the active direction’s accepted project.
Opening an upstream file preserves the downstream project and its save destination.

Shared FEC/verification presentation and final integration retain their separate
acceptance tasks. See the
[workbench overview](workbench.md) for shared controls and presentation limits.

## Full-width IUC comparison

Open the [25 kHz master](../../examples/workbench/upstream/full-width-iuc-performance/25khz/master.merlin.json) or [50 kHz master](../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json). Choose **Simulation Setup** between **Configure Workbench** and **Start**. All eligible IUCs start checked. Clear any you want to skip. In Payload mode, enter the amount and unit. Choose **Per checked IUC** to send that amount on each IUC or **Shared total** to divide it across the checked IUCs. **Preview** shows each IUC’s grant allocation and bit count. **Apply** accepts the selection and policy together. **Cancel** preserves the previous settings. Hover over **Simulation Setup** for the accepted profile and payload.

At startup, **Simulation Setup** is disabled. Selecting a configuration or opening a saved project enables editing once the configuration is accepted. **File → New** enables Setup immediately on the new blank workbench. Choose a PHY configuration before editing or starting a run. During a running or paused simulation, use Setup to inspect the accepted settings and the footer’s **Plan / Progress** to follow the run.

![Upstream Simulation Setup on an opened full-width master](../images/workbench/upstream-simulation-setup-dark.png)

Select **Start**, then open **CMTS Receiver → IUC Performance** after the run. Read verified bits and UFEC alongside BER to see how much traffic the receiver recovered. One Start runs the checked IUCs in ascending order. Choose **Compare IUCs** to compare their independent receiver reports. Stop ends the active run and clears the remaining queue. **File → Save As** preserves the checked set, amount and payload scope. The selector is locked during execution and pause.


### Channel Simulator Workbench

![Upstream channel workbench showing CM correction, physical channel, residual impairment and receiver input](../images/workbench/upstream-channel-workbench-dark.png)

Open **Upstream → Channel Simulator**. Select **Channel Model** to inspect the accepted causal FIR, delay in samples, circular complex noise variance and seed, initial phase in radians and signed frequency offset in Hz. **Preview** validates the displayed synthetic settings. **Apply** adopts them, marks the upstream project modified and clears results from the previous configuration. **Cancel** discards a draft. For captured input, **Replace measured plan…** loads a complete supported input and preserves the association between the capture bytes and their configuration. File → Save or Save As persists the accepted model in the workbench.

Select **CM Pre-Eq**, **Physical response H** or **Effective response C×H** to inspect configured responses before a run. The response viewer offers magnitude, phase, impulse and group delay where defined. A nonzero frequency offset makes a static physical or composite transfer unavailable. **CMTS RxMER** opens the configured residual input. Receiver MER belongs to the receiver instruments.

Follow the waveform from right to left. The CM transmitter is on the right, H is in the center and the CMTS receiver is on the left. Use Tab or Left Arrow to follow the path. Each circular **TP** opens the same instruments as its adjacent endpoint.

After Start completes, **Channel Input** and **Channel Output** open the Spectrum and QAM instrument chooser. Input Spectrum uses actual CM samples after correction. Input QAM uses the corresponding post-correction TX bins. Output Spectrum uses the delivered waveform, including the FIR/delay tail. Output QAM uses raw CMTS FFT bins before equalization. Each viewer identifies its actual tap and reports missing retained data. Spectrum Details controls RBW, window and scale. [Architecture and acceptance](../architecture.md#upstream-channel-workbench).
