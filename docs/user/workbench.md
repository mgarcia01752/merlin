# MERLIN Simulation Workbench

The [README workspace gallery](../../README.md#workbench-overview) shows native downstream and upstream windows side by side. The downstream screenshot uses the [single-capture project](../../examples/workbench/downstream/single/workbench.merlin.json). The upstream screenshot uses the [full-width 50 kHz project](../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json). Both show the ready state before Start.

The [README analyzer gallery](../../README.md#signal-analyzers-and-rxmer-designer) links directly to
the Spectrum Analyzer, QAM, channel response/echo and RxMER instrument guides.
Use the [downstream Designer](measurement-inputs/rxmer-designer.md) or
[upstream CMTS Designer](upstream/synthetic-rxmer.md#upstream-rxmer-designer)
to create synthetic RxMER inputs for the selected direction.
Open **CM Pre-Eq** on the upstream canvas to inspect the applied correction or a
captured update before Start. See [magnitude, group delay and bank selection](upstream/measurements.md#inspect-cm-pre-eq-before-start).

The [Transmitter workbench](transmitter-workbench.md) provides staged test points,
an SA beside TX Output, and OCD/DPD message inspection.

Drop a measurement onto the selected canvas, use **File → New** for a blank project, or use **Open** for a saved Workbench. **Configure WorkBench**, beside
Start, offers **Create New** or **Open Existing…** if no WB is active, then opens
settings after successful creation/opening. It is disabled during a simulation. Its Run/Profiles
tabs set duration, total budget, noise seed and profile checkboxes. You can
configure a partial downstream WB while blocks are yellow; downstream Start requires all green
and a nonempty compatible profile selection. See
[WB configuration](workbench-configuration.md).

Opening a project prepares its editors independently while the current project
remains available. Both sets of retained data share the application's resource
limits. If preparation cannot fit, Open preserves the accepted project, results
and Save destination; cancelling a load also preserves them. The application's
own retained storage also uses part of these limits. During cancellation, the
active run keeps its slot until its worker has actually finished.

Simulation and transmitter-preview controls also consume retained-data capacity.
If a control cannot fit, the current accepted configuration and results remain
available. Closing a view or receiving a result does not release storage still
used by its finishing worker. Starting another run also needs room for its timing
history while the previous timing is still retained. If this preparation cannot
fit, the previous results, timing and configuration stay available.

## Choose an instrument

Start with the [single downstream capture](../../examples/workbench/downstream/single/README.md)
or the [full-width upstream project](../../examples/workbench/upstream/full-width-iuc-performance/README.md).
Inspect configured inputs before Start. For measured waveforms and decoded results,
select a completed run or a partial run with retained observations. An unavailable
tap means there is no usable observation at that stage.

| Question and instrument | Input, stage and calculation | Example and interpretation |
| --- | --- | --- |
| Where do QAM points land? [QAM Analyzer](receiver-workbench.md#calculated-mer) | Select a retained TX or RX stage and loading. Compare matched I/Q errors with reference power for MER and RMS EVM. | [Upstream IUC 11](upstream/instruments.md#qam) shows the 512-QAM boundaries. Zoom leaves the matched sample set unchanged. |
| Where is the power? [Spectrum Analyzer](spectrum-analyzer.md) | Choose a contiguous sample window at the IFFT, TX output or receiver. The FFT gives power density in mV²/Hz or dBmV/Hz. | Compare the single capture before and after windowing. Integrated channel power and density have different units. |
| Where is noise concentrated? [RxMER Viewer](channel-measurements.md#rxmer-captures) and [Designer](measurement-inputs/rxmer-designer.md) | Select a capture or create a flat grid. Inspect [linear residual power](impairments/rxmer.md) after seeded variation, tilt, ripple and notch effects. | [8 MHz notch](../../examples/workbench/downstream/cl-192mhz-8mhz-notch/README.md). A designed loss in dB does not reconstruct an interfering waveform. |
| What response enters the run? [Channel Estimation Viewer and Designer](channel-measurements.md#design-a-complex-channel-response) | Start from unity or a captured complex response. Inspect magnitude and phase before transmission. | Compare the single capture with unity. [Normalized H](impairments/channel-response.md) cannot establish absolute path loss. |
| What did the receiver estimate? [Channel frequency response](receiver-workbench.md#channel-response-and-echo) | Compare the supplied transfer with [received-pilot estimates](receiver-estimation/mce.md) over supported carriers. | Switch the single project between supplied and pilot modes. Preserve gaps without inventing estimates. |
| How does delay vary with frequency? [Group delay](upstream/measurements.md#inspect-cm-pre-eq-before-start) | Choose a CM bank and activation symbol. Delay in ns follows the negative phase slope versus angular frequency. | [Ranging updates](../../examples/workbench/upstream/pre-eq-multipart-ranging/README.md) show transmit correction. This trace alone cannot identify plant delay. |
| Where are reflections? [Impulse response](upstream/response.md) | Select C, H or C×H. Inspect the periodic inverse FFT of the configured transfer. | Compare with [waveform echoes](impairments/waveform-filter.md). Delays can wrap within the transform period. |
| Which cells carry references? [Pilot Pattern Viewer](upstream/pilot-patterns.md) | Select an IUC and spacing. Read pilot positions from the configured minislot allocation. | Follow the IUC 5 diagram. Confirm reception separately with [actual estimates](upstream/receiver-estimates.md). |
| Which profile tolerates this channel? [Profile Performance](receiver-profile-performance.md) | Run selected profiles and compare receiver MER with the Shannon reference and actual decoder counters. | Compare loadings on the notch project. Equal duration can give different word counts. The reference is an ideal limit. |
| Which burst works best? [IUC Performance](upstream/recovery.md#compare-independently-transmitted-iucs) | Compare separately transmitted IUCs using measured MER, duration, compared bits and LDPC iterations. | Use the full-width project. Keep payload budgets visible when comparing error rates. |
| Did decoding succeed? [FEC Monitor](fec-monitor.md) | Inspect clean, corrected and uncorrectable words and iterations after decoding. | [Stress test](impairments/experiments.md#finding-the-post-fec-error-boundary). A failed word can still have zero observed payload errors. |
| Did the payload survive? [PRBS-RX and BER](validation/README.md) | Divide independently observed errors by compared bits. Check generated, unverified and compared totals. | [Ideal burst](../../examples/workbench/upstream/ideal-25khz/README.md). Zero compared bits gives no BER. |

## Presentation limits

If a new plot, selector or help view cannot fit, MERLIN displays **Presentation
limits reached; previous view preserved.** The previously displayed observation
and its selection stay together. Native Stop, Pause and completion remain live;
a successfully applied configuration or saved export remains successful even
when its optional display details cannot be replaced. Start waits for a valid
current presentation.

Closing a window frees its open-view slot. Its hidden data may still be retained;
closing alone does not promise that a larger replacement will fit. Try a smaller
inspection or clear the relevant inputs through their normal controls. Save the
accepted project before restarting if you need to release all retained views.
A rejected optional display does not change the scientific simulation limits.

The [original presentation-limit capture](../images/workbench/presentation-limit-dark.png) records the notice in the desktop version used for acceptance.

Actions throughout the workbench and its windows share rounded buttons with
consistent spacing and visible keyboard focus. Apply accepts an editor's draft;
Cancel or X discards it. Close dismisses a viewer. Tabs, diagram symbols and
capture-tree arrows retain their own shapes. See
[workbench configuration](workbench-configuration.md) for the shared controls.

The native Qt workbench has persistent **Downstream** and **Upstream**
folder-style tabs below the shared menus. The tabs fit their labels and share an
edge with the canvas; the selected tab joins its page.
An asterisk after a tab name, such as **Upstream\***, means that direction has
unsaved configuration changes. Saving the active project clears its marker. Saving
a combined project clears both markers.
Switching tabs preserves each direction's work. One simulation can run at a time;
a paused run still owns that slot. The lower-right controls always address the
selected direction. To stop or resume a downstream run while viewing Upstream,
return to Downstream. The other tab displays which direction is active.

Downstream opens the existing single-channel system diagram. Click
OFDM Channel Descriptor (OCD), PRBS-TX, CMTS Transmitter, Channel Simulator,
CM Receiver, PRBS-RX or one
of the measurement-input blocks to open its section dialog. Close the dialog
or press Escape to return. Use **Settings → Global → Light/Dark mode** to change the palette and icon
across all windows. The change applies immediately and lasts for this session.

Use the [curated workbench examples](workbench-examples.md) for downstream single/multiple
RxMER inputs or runnable upstream ideal/synthetic measured configurations. Native Open begins in that examples root;
future installed desktop packages must ship the same portable WB bundles.

The left icon/WB gutter and large internal branding header are removed so the
diagram uses the available space. Shared File, Settings, About and update actions
remain above the tabs. PRBS-RX opens a structured
[comparison summary with payload graphs](closed-loop-workbench.md#inspect-actual-results).

![Downstream workbench with its selected folder tab](../images/workbench/unified-downstream-dark.png)

The Upstream tab shows **CMTS Receiver ← Channel Simulator ← CM Transmitter**
with the same canvas framing as Downstream. Samples travel from the CM on the
right to the CMTS on the left. The separate CMTS Configuration group connects
directly to CMTS Receiver. Both diagrams share solid arrows, block sizing, row
spacing, dotted grids and accented configuration groups. Upstream keeps scrolling
in narrow windows. Its [configuration editors](upstream-workbench.md) load a native upstream
JSON document and apply supported settings through Rust validation. The shared
controls run upstream simulation; PRBS-RX shows its actual independent recovery
and partial-report coverage. See [upstream execution](upstream-workbench.md#run-and-inspect-results)
and the [QAM, spectrum, response and original RxMER instruments](upstream/instruments.md).
Missing data is shown as unavailable. File Save and Save As use the active
direction's project. Open detects the file's direction and guards that tab's
unsaved changes; each direction retains its own destination. Settings and About
remain available from either tab.

![Upstream workbench with its selected folder tab](../images/workbench/unified-upstream-dark.png)

The revised diagram groups **OCD** and **DPD** inside **CMTS Configuration**
at the left. Click either card to open its own editor. Their shared connector
feeds CMTS Transmitter; their status stripes still reflect independent validation.
PRBS-TX, RxMER and PRBS-RX align above CMTS Transmitter, Channel Simulator and
CM Receiver.
All cards retain the same keyboard, hover and light/dark behavior.

OCD/DPD merge at the center of their two cards; DS Channel Estimate branches
equally into the centers of Channel Simulator and CM Receiver. The old supplied-H
caption is removed. Downstream and Upstream startup cards show their headings
and readiness stripes without CM PNM file-type notes. The supported downstream
capture families remain:

| Block | CM PNM File type (CM-OSSI I27) |
| --- | --- |
| DPD | `CmDsOfdmModulationProfile` (§D.2.14) |
| RxMER | `CmDsOfdmRxMer` (§D.2.8) |
| DS Channel Est. | `CmDsOfdmChanEstimateCoef` (§D.2.6) |

These names identify accepted file types, not new required-input rules. DS
Channel Estimate still permits the configured flat/unity response without a
capture. The header now has a pulse beside the title leading toward the logo,
plus a separate fine underline below.

Every popup has a circular **X** in its upper-right title bar, as well as its
existing **Close** or **Cancel** button. X dismisses only the current popup;
editor drafts are not applied. Closing a nested analyzer returns to its parent
window and does not stop the main simulation. Escape remains available.
Native file pickers use the operating system's own window controls.

Dialogs show concise, task-focused text. Bottom notes appear for errors,
missing/partial data, import details, display limits or important measurement
assumptions. About keeps product, version and useful project actions; implementation
details and development-status messages are omitted.

The standard menu bar at the top is **File | Settings | About**.
Choose **About → Terminology** to open the [terminology guide](terminology.md)
on MERLIN's GitHub page in your default browser. This online guide requires
internet access. File contains
**New**, **Open**, **Save** and **Save As** for self-contained `*.merlin.json` workbenches.
Original PNM/payload bytes and accepted block settings are embedded; see the
[run/save guide](closed-loop-workbench.md). Load individual captures in their dialogs.
About shows the active icon, compiled version, MERLIN's expanded name and project
link. Matching **Project on GitHub**, **Report Issue** and **Check For Updates**
buttons open the project, issue form and existing update dialog. The buttons
keep equal widths large enough for their text and stack vertically when the
window or font size leaves too little room for one row. The issue form
opens in your browser for you to complete. Title bars use consistent
initial capitals and the light/dark icons share transparent rounded corners.

![About menu with online Terminology link](../images/workbench/about-menu-dark.png)

![About MERLIN](../images/workbench/about-dark.png)

Qt layout capture; the displayed version is example data.

The instruction banner and standalone theme button have been removed.

![Global appearance settings](../images/workbench/settings-global-dark.png)

The workbench includes an editable **OFDM Channel Descriptor (OCD)** dialog. PRBS-TX supports source configuration. Channel Estimate and RxMER use the shared
[measurement viewer](channel-measurements.md); CMTS Transmitter opens its staged
[workbench](transmitter-workbench.md), with the shared
[Spectrum Analyzer](spectrum-analyzer.md) attached at TX Output.
The [Receiver Workbench](receiver-workbench.md) adds NCP/PLC/data-profile
QAM selection and an independent SA test-point selector.
DPD and measurement blocks support capture input. Configure Receiver and enable
PRBS-RX independent comparison to complete next-run readiness. The lower-right
Start, Stop and Pause/Resume controls drive the accepted public downstream Rust
API through a bounded serial worker. Each run retains its accepted original
inputs and actual backend observations. Pause and cancellation preserve that
session; changing accepted inputs invalidates old views and prevents a late
worker result from replacing them. Independent response and RxMER epoch
association tolerances remain separate. Pause and Stop keep the execution slot
until the worker has stopped. If Receiver Apply cannot admit a changed
configuration, the accepted receiver choices and previous result remain available.
Receiver instruments read real retained observations, including matched NCP
constellations and bounded profile/bin/symbol selection.

Development proceeds left to right from OFDM Channel Descriptor (OCD). RxMER sits
above Channel Simulator and points down into it. DS Channel Estimate sits below
the gap between Channel Simulator and Receiver; its connection splits to both.
Click either input block to edit its existing configuration. The top dashed
comparison line is removed; PRBS-RX still controls independent original/recovered
verification through its dialog.

Measurement input blocks accept supported binary PNM and decoded JSON. The existing
[channel CLI](channel-runner/cli.md) remains available for actual simulations.

See [Qt setup and VM launch](../development/qt.md) and the
[UI checklist](../development/ui-checklist.md). The interface remains in the dev
phase; initial Ubuntu targets require separate native validation.

## PRBS-TX options

Open **PRBS-TX** to edit the continuous PRBS15 seed in the shared grid. The downstream editor also accepts exact file bytes and optional finite fill.

- **PRBS15:** set a nonzero seed from 1 to 32767; the initial draft uses 32767.
- **File:** select a file through the OS picker. Rust preserves its exact bytes
  and reports filename, size and SHA-256. Text is not re-encoded. Maximum: 16 MiB.
- **Append PRBS15:** optional and initially off. Set a total meaningful-bit target
  including the file, plus a separate seed. The target must be at least the file's
  bit count and at most 134217728 bits. A summary shows how many bits are appended.

Without append, a file is sent once and followed by idle/filler. Empty files are
allowed; positive fill can supply finite traffic. The total need not be byte-aligned.
Run duration is configured separately and does not guarantee complete file recovery.
See the [source editor guide](source-input.md) for actual dark VM screenshots.
Apply accepts a validated source for the next run; Cancel preserves the previous
selection. Only explicit acceptance makes PRBS-TX green. Other blocks and run
integration must also be ready before Start is available.

See [PRBS15 behavior](simulation/prbs.md) and
[file and fill behavior](simulation/file-source/README.md) for existing Rust support.

## Block status

Blocks show their name only. Their left stripe indicates status:

| Color | Meaning |
| --- | --- |
| Green | Complete: the block's requirements are satisfied. |
| Yellow | Needs attention: required input/configuration is missing, or the direction needs accepted settings. |
| Red | Error: an input, configuration or processing failure has a diagnostic. |
| Gray | Upstream **Not used** for optional RxMER. |

Hover over a block, or focus it with the keyboard, to see its status and reason.
Screen readers receive the same explanation. Click the block for its dialog.

The overview above shows an accepted, ready configuration.

To create OCD and DPD together, open **File → Downstream CMTS configuration**.
The wizard builds one physical OFDM channel with up to eight profiles. Use **Add profile** for another ID and **Add span** for a modulation change within one ID. After Apply, **Configure WorkBench → Profiles** selects which IDs to run. [Wizard steps and screenshots](workbench-configuration.md#build-a-downstream-profile-without-a-capture)

**OCD stays yellow until a compatible modulation-profile input is accepted and
its settings are valid.** Applying a compatible profile through DPD turns both
blocks green. Missing input is yellow; an accepted input that becomes incompatible
is red. A rejected draft remains in its editor with a diagnostic and preserves
the accepted selection. Applying timing settings alone does not satisfy the input
requirement.

**Downstream Start requires every block to be green.** A yellow or red block disables it.
Green before a run means configured and ready; comparison results are not needed
to start the run. Start is enabled only for an idle worker and a fully validated
frozen request. Optional inputs may satisfy readiness through an explicit valid
bypass/default mode when those controls are implemented.

Receiver remains yellow until its full-request configuration is applied; PRBS-RX
requires independent comparison acceptance. Visiting analyzer tabs has no effect.
Optional measurement inputs will not be required for every future run.

Upstream Start follows its accepted native configuration and the shared execution
slot. An ideal example shows a neutral RxMER stripe. A green PRBS-RX stripe
means automatic independent comparison is enabled. Open PRBS-RX after a run
to see actual recovery. The accepted stripes stay steady through Start, Pause and Stop. See the [upstream guide](upstream-workbench.md).

## Edit OFDM transmission settings

Click **OFDM Channel Descriptor (OCD)** in the diagram to open its Parameter/Value tree. Expand
or collapse **Symbol timing**, **Interleaving** and **Modulation Profile**. Edit
cyclic prefix, roll-off period and time-interleaver depth in the Value column.
Select a row or focus its dropdown to read its description and specification
reference below the tree.

![OFDM Channel Descriptor (OCD) in the native dark workbench](../images/workbench/ofdm-settings-dark.png)

The **Modulation Profile** branch shows Profile ID, Source file and Subcarrier
assignments. Values start blank; applying a profile in DPD fills them. Removing
the accepted input clears them again. Application defaults do not imply that a
profile has been selected.

DOCSIS uses **OFDM Channel Descriptor (OCD)** for common channel parameters and
**Downstream Profile Descriptor (DPD)** for profile parameters, including modulation
assignments. They are separate concepts (MULPI 3.1 I25 §§6.4.40–6.4.41; PHY 3.1
I20 §7.5.13.4). The previous Channel context label has been removed. Bandwidth and
spacing remain in the core configuration but are not editable in this dialog;
the imported profile supplies the channel grid. This dialog alone does not
configure a complete transmission or import/export a complete OCD message.

**Apply** validates the draft in Rust and retains it in this application session.
Invalid combinations remain open with an error and do not replace the last
accepted configuration. Roll-off must be shorter than the prefix. Interleaver
depth must be at most 16 for 25 kHz spacing or 32 for 50 kHz spacing. Zero roll-off
is evaluation-only. The interleaver-depth limit uses the channel spacing held by
Rust. Changing accepted inputs revalidates their compatibility.

**Cancel** or **Escape** discards edits. Reopening restores the last applied
values. **Reset defaults** changes the draft to MERLIN's application defaults;
press Apply to accept them. These defaults are not mandated by the specification.
See [transmission settings](transmission.md) for the supported values and units.

Accepted settings are saved with **File → Save / Save As** and restored with
**Open**. The bundled `resources/registry/ofdm-settings.json` describes editor
fields; the workbench JSON stores accepted values and original input bytes.
See the [run/save guide](closed-loop-workbench.md#save-and-reopen).

## Downstream Profile Descriptor (DPD)

Click the **Downstream Profile Descriptor (DPD)** block. **Open File** accepts a
binary modulation-profile PNM capture (including `.bin`/`.pnm`) or supported
decoded JSON. **Restore Workbench** discards pending edits and restores the
last applied capture and profile ID from the current WB, including a WB opened
from JSON. It is disabled until a profile has been applied. Detection uses file
contents, not the extension.

![Native DPD capture input tree](../images/workbench/dpd-input-dark.png)

Expand File information, Channel information and Profiles. Choose a profile from
the dropdown or its tree row; inspect numbered **Range** entries and select rows
for details. Input provenance is separately expandable. Values are read-only.
**View Profile…** opens MERLIN’s profile viewer with profile overlays, dB/bit-loading
selection, carrier filters/lanes, gross Profile BW, mouse zoom and **Full Span**.
Profile toggles only change the viewed traces;
it does not apply a profile or run the simulation. Filenames are hidden here;
original file identities remain in saved WB provenance.

**Apply** validates compatibility with accepted OCD settings and accepts the
selection for this session. **Cancel/Escape** discards staged changes. **Remove
input** stages removal; Apply commits it and returns OCD/DPD to yellow. Rejected
files preserve the previous draft and accepted selection. Nothing overwrites the
original file. This does not start a simulation or save a workbench.

See [supported profile files and limits](measurement-inputs/modulation-profile.md).

## Drop measurement files

Select **Downstream** or **Upstream**, then drag local files from your file manager onto the canvas. A first accepted file creates an unsaved project on that tab. You can add files individually or together. MERLIN checks their contents even if a file has an unusual extension. Use **File → Open** for a saved `*.merlin.json` project.

| Tab | Files you can drop | Where to inspect them |
| --- | --- | --- |
| Downstream | Modulation Profile, CM RxMER or DS Channel Estimation | **Downstream Profile Descriptor (DPD)**, **RxMER**, or **DS Channel Est.** |
| Upstream | UCD, CMTS RxMER or CM Pre-Equalization / Update | **UCD / OFDMA Configuration**, **RxMER**, or **CM Pre-Eq**. The capture viewer lists the admitted originals for that family. Applying a captured Pre-Eq update requires its compatible base and measured plan. |

To try downstream, drop the three binary files in the [single-capture example](../../examples/workbench/downstream/single/). A second RxMER can add an observation from another capture time on the same grid. Open the measurement blocks to inspect their values. The normal source, profile and receiver readiness checks determine when Start becomes available.

After a drop, the canvas shows the number accepted and the most recent filename. If a file is incompatible, the popup identifies the measurement and field. Read **In Workbench** and **In dropped file** side by side to see what differs. For a mixed batch, the footer count identifies which rejection you are reviewing. **Remove Dropped File** dismisses that rejection and moves to the next one. **Cancel** closes the popup. Compatible files in the same batch stay accepted. **Restart Selected Workbench** asks for confirmation and then uses the ordinary unsaved-project decision for that tab. Cancelling while checking a batch discards the entire unpublished batch.

![Native MERLIN import popup identifying a different downstream cable modem](../images/workbench/pnm-drop-incompatible-downstream.png)

[See a downstream file dropped onto the upstream tab in the light theme.](../images/workbench/pnm-drop-incompatible-upstream-light.png)

Upstream captures can be inspected and saved before an executable channel or grants exist. Applying a Pre-Eq update requires the matching applied bank and explicit evidence of the operation, probe and activation order. Drop the initial bank, then its associated measured plan and update. A rejected update must be dropped again. [Upstream measurement association](upstream/measurements.md).

## Workbench configuration files

Use **File → Open**, **Save** or **Save As** for self-contained JSON workbenches.

An upstream project saved after editing an associated RxMER keeps the original measured plan and the per-source changes. Reopening restores the edited input, its playback policy and the original capture evidence. Older MERLIN versions that predate derived measured plans can open the original project. Use **Save As** to keep both project files. [Loaded-source Designer](upstream/synthetic-rxmer.md#upstream-rxmer-designer).
Save and Save As write the active direction's accepted project. Each direction
keeps its own destination and unsaved state; normal Save does not combine both
projects. New clears only the selected direction. An upstream project can be saved after its first accepted measurement or configuration.

Open detects the file's direction and asks about that target's unsaved changes,
even when the other tab is selected. Save/Discard/Cancel preserves the unrelated
project. A successful Open selects its direction; cancellation or failure keeps
the current tab and accepted data. Closing asks about both dirty projects before
shutting down. Save runs in the background; wait for an atomic write already in
progress to finish before closing.

![Native Save/Discard/Cancel prompt for the actual target project](../images/workbench/unsaved-upstream-target-dark.png)

The main Open chooser filters to **MERLIN Workbenches (*.merlin.json)**,
so example PNM files and metadata are hidden while folders stay navigable.
Individual input-block pickers keep their own selection behavior.
Open shows a loading window with the current step and an animated activity bar while
validating embedded captures. The application remains responsive. **Cancel**
keeps the current workbench; an active preparation stage finishes in the
background before the loader closes. Opening a file never starts a simulation.

Source, profile and measurement Apply accepts the matching simulation inputs and
saved section together. A retained-data limit error keeps the previous accepted
configuration; the staged edit remains available for correction or cancellation.
Open rejects a prepared input replacement if its target changed during loading.
It also checks the prepared receiver and transmitter against the destination's
retained-data limits before replacing the current project or Save destination.
If that admission fails, the previous configuration and results remain available.
The same protection applies to New: a failed blank-workbench admission preserves
the current project, editor state and Save destination. Opening or modifying an
input editor can also report a retained-data limit; its previous accepted input
remains available. New keeps the current light/dark appearance choice.
Original-input protection belongs to this application host. Save protects originals
still owned by either direction; successful Open/New releases only the replaced
direction's protection after self-contained project adoption succeeds.
RxMER export preparation also keeps its previous ready snapshot when replacement
admission or worker startup fails; cancelled replacement work restores it after
the worker stops.
Save continues to use the accepted original input bytes and hashes.

The bar indicates activity, not a completion percentage. Timing is hidden during
normal loading. Launch with **--debug-ui** to show **Time since Open**, which
includes file selection, reading and validation; it is not simulation time or
an estimate of time remaining. See the [debug controls](../development/debugging.md).

![Workbench loading](../images/workbench/workbench-loading-dark.png)
The [run/save guide](closed-loop-workbench.md#save-and-reopen) describes stored
settings, embedded PNM files, limits and atomic replacement behavior.

Channel Simulator provides staged input/model/output navigation and a Spectrum/QAM
chooser at each signal boundary. See [channel inputs and instruments](channel-measurements.md),
[combined loss/echo preview](impairments/waveform-filter.md#combining-loss-and-echoes)
and [additional tilt/cable loss](impairments/additional-loss.md).

Desktop setup and **About → About MERLIN → Check For Updates**: [Ubuntu desktop guide](install/ubuntu-desktop.md).

Profile comparisons: [Receiver Profile Performance](receiver-profile-performance.md)
shows measured MER, the ideal profile reference and independent per-profile FEC
counters. Receiver configuration selects all imported profiles or the applied
profile only, and saves this run mode with the WB.

Configuration dialogs place **Apply** then **Cancel** together at the lower
right. Apply accepts the draft; Cancel and the title X leave accepted settings
unchanged. Read-only instruments use Close.

See the [FEC Monitor](fec-monitor.md) for decoder outcomes, recovery and retained
codeword records.

Designer-generated capture batches now retain their admitted storage while waiting
for completion polling and editor staging. Cancelling, changing a baseline or
rejecting a replacement because of the shared resource limit preserves the existing
editor captures. Successful generation still stages a draft; use the existing
parent Apply action to accept it. Parsed generation/export recipes and selection
snapshots also remain admitted until their worker completes; cancellation keeps
those charges while the worker is still finishing. Queued failure details are
also admitted. If those details cannot fit, MERLIN reports a fixed retained-data
limit message and preserves the previous accepted editor or ready export.
A completed export also retains its queued path/summary status. If those details
cannot fit after a successful write, the message explicitly says **Export saved**;
the output remains intact, and the unavailable path is not displayed. Cancelled
and failed exports have distinct messages. Existing destinations remain protected
from overwrite. This change does not alter the recipe, measured source data or
export formats. Simulation and transmitter-preview
workers also admit queued failure details. If details cannot fit, a fixed message
is used; previous accepted results remain protected. The unified sessions preserve independent direction state under one active-run
slot; retained-data and presentation limits remain separate.

Receiver Apply help also retains admitted error details. If those details cannot
fit, the existing fixed limit message appears without generated help; accepted
receiver settings and results remain available.

Updater restart recovery is separate from File → Save. It preserves both projects,
their independent destinations and unsaved-change flags, the active tab and theme.
Installation waits for the private bundle to finish writing. See the
[Ubuntu update flow](install/ubuntu-desktop.md) and
[Windows update flow](install/windows.md) for retry paths and platform limits.
Unapplied drafts and simulation results are excluded.

The [original restart-recovery capture](../images/workbench/workbench-dual-project-recovery-dark.png) records an upstream run after both projects were restored.

## Help and chart details

Hover or focus a known workbench
message for its suggested fix; click or press Enter/Space/F1 for the offline
[FAQ](faq.md). About → FAQ opens the offline index. Help lookup uses the
bounded bundled catalog without keeping a permanent parsed copy. Duration suggestions
use the current playback settings.
Spectrum acquisition details appear below the axes and can be hidden with
**Details**, independently of warnings and power readings.

![Bundled FAQ with playback timing advice](../images/workbench/playback-faq-dark.png)

## Open a workbench from the command line

Launch the built desktop with a workbench path to skip the file chooser:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
./apps/qt/target/release/merlin-qt \
  --workbench examples/workbench/downstream/multi-rxmer-2/workbench.merlin.json
```

Or read its JSON from standard input:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
./apps/qt/target/release/merlin-qt --workbench - \
  < examples/workbench/downstream/multi-rxmer-2/workbench.merlin.json
```

Use the VM desktop terminal and the same Qt environment as your normal
[development launch](../development/qt.md). Standard input is consumed only
when `--workbench -` is explicitly requested. File and stdin imports use the
same background validation, capture checks and input limits as File → Open.
A pipe must finish writing and close its stream before import can complete;
cancellation takes effect when an active read or preparation stage returns.

File input becomes the workbench Save destination. Standard input has no saved
path, so first Save asks for one. Invalid input leaves the existing workbench
unchanged and shows an error; opening never starts a simulation. Do not combine
`--workbench` with automatic update recovery (`--restore-update`).

Add `--debug-ui` for loading timing. Use `--help` for startup usage or
`--check-workbench FILE` to validate a current downstream or upstream project
without a desktop or simulation run. Legacy downstream files retain their
existing complete-receiver check and diagnostics.

The [receiver-mode guide](receiver-estimation/modes.md) compares all three
Receiver Configuration choices and their channel/noise sources.

The optional [MCE receiver](receiver-estimation/mce.md) estimates correction from
received pilots. The separate [Waveform Channel](impairments/waveform-filter.md)
models static sample delays and bounded CM-response reconstruction. Both remain
explicit choices; default workbenches retain supplied-H reference correction and
the per-subcarrier channel model.

On either tab, use **Simulation Setup** beside **Start** to choose allocation-driven execution or an exact meaningful payload. See [execution controls](simulation/execution-control.md).

![Light-theme upstream capture viewer after dropping a CMTS RxMER file](../images/workbench/pnm-drop-upstream-rxmer-light.png)
