# Workbench configuration

Choose **File → New** to create a blank workbench, or **File → Open** to load
one. **Configure WorkBench** sits in the lower-right run controls on both tabs. It is
available while idle: without an active WB, it asks you to **Create New** or
**Open Existing…**, then opens settings. Cancel or X dismisses the choice; a
canceled or failed Open does not open settings. It is disabled during a simulation.
The rounded control row highlights Start and keeps Stop and Pause equally sized.
The same action style appears in inputs, instrument windows, settings and About,
including Close and the aligned Apply/Cancel row. Existing actions and shortcuts
work as before; disabled actions remain unavailable.

![Workbench controls](../images/workbench/unified-downstream-dark.png)

![Create or open a workbench](../images/workbench/workbench-entry-dark.png)

A successful first Save also creates and activates a WB. A canceled or failed Open
preserves the current WB. New asks before clearing an active WB; save first to
keep your edits.

Numerical editors share **Parameter**, **Value**, and **Unit** columns. Tab moves
between editable cells. Open a fixed-choice cell with Space, choose an option
with the arrow keys, and press Enter. A free-entry cell retains its editor’s
precision. RxMER range adjustments put each record on one row.
Apply accepts the current draft and Cancel discards it.

## Run

Set observation **Duration per Profile**, **Total Active Run Budget** and
**Noise Seed**. The budget covers the entire selection, excluding paused time.
Each profile starts an independent simulation with the same accepted channel,
source and seeds. Profile capacity can change the number of processed codewords.

**Noise Seed** chooses the simulated noise pattern. Keep the same seed and
configuration to repeat a run; change the seed to try a different noise pattern
at the same target noise level. It does not set noise strength or the PRBS data
seed. Hover over the label or value, or focus the value with Tab, for this help.

![Downstream run grid with duration, active run budget and noise seed](../images/workbench/workbench-configuration-run-dark.png)

## Profiles

Check the profile IDs you want to run from the imported capture or applied wizard design. **Select All** checks
them all; **Clear** unchecks them all. New WBs initially use only the applied DPD
profile. Imported legacy WBs retain their saved all/applied behavior. Changing
run selections does not change the DPD applied profile or capture bytes.

![Workbench profile selection](../images/workbench/workbench-configuration-profiles-dark.png)

An empty selection can be saved, but Start stays disabled. Import a DPD or apply a manual CMTS design to populate the choices. If a different DPD removes a selected ID, choose a valid selection
before starting. Compatible selected profiles run in captured-ID order; failures
are reported rather than silently substituting another profile.

Apply accepts this dialog's draft; Cancel/X discards it. Configuration is available
while input blocks are yellow so you can complete setup in any order. Start
requires accepted input compatibility, receiver options, independent comparison,
a selected profile, all-green blocks and an idle worker.

**Receiver → Configure Receiver…** retains only receiver correction mode and
LDPC iteration limit. They remain part of the same accepted WB configuration;
editing either dialog preserves the other settings.

Save and Save As write direction-tagged schema-3 JSON for runnable workbenches
and schema-2 JSON for incomplete downstream editors, including selected IDs and
original inputs. Open accepts schema 1/2 with their original all/applied semantics;
unsupported versions and invalid/duplicate/missing profile IDs are rejected
before changing the current WB. Update recovery uses the same saved settings.
Run results and unapplied editor drafts are not configuration.

See [run/save](closed-loop-workbench.md) and
[receiver profile performance](receiver-profile-performance.md).

All configuration editors use **Apply** then **Cancel** in one row at the lower
right. Apply accepts the changes; Cancel or the title X discards the draft.
Secondary actions such as Reset defaults stay to the left.

## Build a downstream profile without a capture

On an empty downstream tab, choose **Configure WorkBench → Create New → CMTS Wizard**.
Choose **Next** on Existing inputs and on unchanged pages. After editing a later page, choose **Check**. Success highlights **Next** immediately. An invalid setting opens a diagnostic and keeps Next disabled. Final review checks every transmitter profile and retained measurement
association. The Channel plan supplies a random local unicast MAC for a new
synthetic channel. You may enter a different nonzero unicast address. Choosing
a measured grid preserves the captured identity. [Saved JSON fields and example](api/projects.md#downstream-cmts-wizard-fields)

The wizard button sits in the lower left of both the Run and Profiles pages.
On an existing project, open **File → Downstream CMTS configuration** to edit it.
[Workbench Configuration entry](../images/workbench/cmts-wizard-entry.png)

1. **Existing inputs.** Choose **Use measured grid** to reuse a capture’s identity and physical coordinates, or continue with manual geometry. A retained RxMER or channel estimate must be compatible. To replace an imported DPD, stage its removal and confirm on the final page.
2. **Channel plan.** Set the carrier-zero frequency, occupied bandwidth and spacing. The frequency range, physical edges, carrier count and FFT size update as you edit. Use Hz, kHz or MHz for frequency entry. Hover over each label for help. A new manual channel uses the workstation time. [Live channel grid](../images/workbench/cmts-wizard-channel-plan.png)
3. **PLC placement.** Choose the first PLC carrier center or the group center. Switching references preserves the same physical placement. On the default grid, entering 450 MHz for the first carrier places the lower edge of the protected band at 447.2 MHz. **Use nearest** changes the draft to 449.8 MHz, placing that edge at 447 MHz. **Keep editing** preserves the original entry. [PLC coordinates](../images/workbench/cmts-wizard-plc-placement.png) · [Placement warning](../images/workbench/cmts-wizard-plc-warning.png)
4. **Symbol timing.** The left grid sets the timing. The right panel shows the resulting symbol clock and **Interleaver latency**. The latency shows how long the matched transmitter and receiver delay the last cell of a codeword after the packer places it. Depth 16 at 25 kHz with a 512-sample prefix gives 15 symbol periods, or 637.5 µs. Change depth, prefix or spacing to see the result update. The plots show the two symbol windows and the usable guard against delayed echoes. [Timing terms](terminology.md#interleaver-drain) [Symbol timing and echo protection](../images/workbench/cmts-wizard-symbol-timing.png)
5. **Exclusions and pilots.** Choose **Add** to reveal an interval. Enter its first carrier center and exclusive end on the same row, in MHz, kHz or Hz. Red bands mark excluded carriers. The grid below shows the resulting envelope, data-eligible, excluded, continuous pilot and PLC carrier counts. Data-eligible counts precede symbol-dependent scattered pilots. The graph and counts keep the last checked allocation while you edit. Choose **Check** to update both and continue. [Pilot and PLC allocation](../images/workbench/cmts-wizard-pilot-allocation.png)

   Under **Advanced carrier and pilot settings**, choose **Add** for each individual exclusion. Enter the carrier center and select MHz, kHz or Hz on that row. Changing units preserves the frequency.

   **Continuous pilot density** is the DOCSIS placement parameter *M*. A continuous pilot transmits a known reference on the same carrier every OFDM symbol. MERLIN defaults to 48 additional pilots per 190 MHz and accepts 48–120. Rust scales the target to the span between the outermost active carrier centers and checks eligible locations and isolated regions. The **Continuous pilots** total includes the eight predefined pilots around the PLC. For example, the default full-width plan shows 56 continuous pilots: 48 additional plus eight predefined. Choose **Check** to see the count for your allocation. [Pilot-placement algorithm](../../crates/ofdm/src/transmission/layout/continuous.rs)

### Create and switch between profiles

On step 6, **Add profile** creates another profile on the same channel. Choose it from **Editing profile**, set its unique **Profile ID** and base modulation, then choose **Uniform**, **Frequency spans** or **Skip modulation**. With frequency spans selected, **Add span** changes loading within that profile between an inclusive first carrier center and an exclusive end. Other eligible data carriers keep the base loading.

Choose **Skip modulation** under **Assignment** to alternate QAM over the full channel, or select it on an individual frequency span. This enables the CableLabs **Skip** attribute. Select **MainModulation** for positions 1, 3, 5 and **SkipModulation** for positions 2, 4, 6. Position 1 is the first physical carrier in the range. Protected positions keep their functions and the pattern continues across them. Apply the dialog, then Check the profile. The two QAM choices and frequency bounds survive Save/Open. [CableLabs CCAP-OSSI, Table 181](https://account.cablelabs.com/server/alfresco/8a23d1b7-fbd5-4da0-b128-6da766fc9737#page=179).

![Step 6 showing MainModulation and SkipModulation in the native editor](../images/workbench/cmts-wizard-skip-modulation.png)

You can keep **one to eight profiles**. **Remove profile** removes the selected draft profile. The wizard keeps at least one. The physical bandwidth belongs to the channel once. Compare the per-profile rates to see the effect of modulation changes.

![Step 6 with eight profiles and a mixed 256-QAM and 1024-QAM assignment](../images/workbench/cmts-wizard-profile-bandwidth.png)

In this 25 kHz example, all eight profiles share **192 MHz** of occupied RF. The selected profile has **186.730 MHz** available to data after exclusions, PLC and pilots. Of that, **29.567 MHz** carries 1024-QAM and the rest carries 256-QAM. The estimated **1461.62 Mbit/s** is the gross modulation rate averaged over the pilot cycle, including cyclic-prefix time and before NCP scheduling or FEC. Use receiver results to inspect actual payload delivery.

### Review, save and export

Step 7 summarizes the common channel, PLC, timing, profile count and active profile. **Details** lists the individual IDs and loadings. Confirm any staged input removals, then choose the action you need.

| Action | What it saves |
| --- | --- |
| **Export PNM** | Writes every configured profile into one synthetic modulation-profile PNM file at a new destination. You can load it through the DPD dialog. |
| **Apply** | Accepts the channel and profile catalog in the current downstream Workbench. Source, measurement and receiver readiness are checked separately. |
| **File → Save** | Saves the editable wizard settings, profile IDs, span labels and other Workbench inputs so you can reopen the entire project. |

[25 kHz mixed-profile review](../images/workbench/cmts-wizard-review-dark.png) · [50 kHz uniform-profile review](../images/workbench/cmts-wizard-review-light.png) · [DPD import and inspection](measurement-inputs/modulation-profile.md) · [Design and validation](../development/features/downstream-cmts-wizard/design.md)

### Downstream designed channel transfer

From **DS Channel Estimate → Channel Estimation Designer**, select Unity or
the applied CM estimate, then choose an echo preset. Change echo delays (µs),
relative voltage levels (dBc) or phases (degrees) in the table. The phase
reference is complex baseband DC. The Reflection tunnel models two impedance
steps. Advanced settings expose truncation, return loss with phase and captured
FIR fit limits. The frequency and impulse plots use the current draft. Apply
accepts it for the next run. Select the MCE checkbox to change receiver mode
at the same time. Cancel discards all designer edits.

The existing downstream receiver section persists `channel_filter.mode` as
`designed` and `channel_filter.recipe` as a version-1 object. It contains
the original physical `grid`, `baseline`, `preset`, ordered `echoes` and
optional `tunnel`. A captured baseline binds the decoded SHA-256 and records
the maximum delay, causal shift and both complex-error tolerances. The
original measurement remains embedded and can be selected again after using
unity. The preset name records the starting point. Rust derives the modified
indicator from the current values. Existing diagonal, echo and captured-FIR
projects retain their original modes. [Design and preset definitions](../development/features/ds-channel-designer/design.md)
