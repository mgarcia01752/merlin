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

Check the imported captured profile IDs you want to run. **Select All** checks
them all; **Clear** unchecks them all. New WBs initially use only the applied DPD
profile. Imported legacy WBs retain their saved all/applied behavior. Changing
run selections does not change the DPD applied profile or capture bytes.

![Workbench profile selection](../images/workbench/workbench-configuration-profiles-dark.png)

An empty selection can be saved, but Start stays disabled. Import DPD to populate
the choices. If a different DPD removes a selected ID, choose a valid selection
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

Select **Downstream → Configure Workbench → New**. Click **CMTS Wizard** at the
lower left of Workbench Configuration. The same button is available on Run
and Profiles. You can also choose **File → Downstream CMTS configuration**.
[View the button in Workbench Configuration](../images/workbench/cmts-wizard-entry.png)
The wizard opens the current project's inputs. Select **Use measured grid** to copy
the capture's physical coordinates and identity, or continue with manual geometry.
A retained RxMER or channel estimate must match the proposed configuration. To
replace an imported DPD, stage that input for removal and confirm on the last page.
Cancel discards the draft and preserves the original files.

Choose the occupied bandwidth and spacing, then enter either the first PLC carrier
center or the PLC group center. Use the unit selector for Hz, kHz or MHz. Hover over
a parameter for help. New manual profiles use the workstation time. The reference selector preserves the physical
placement. Continue through symbol timing, exclusions, automatic pilots and
modulation. For mixed loading, enter **Frequency spans** using the inclusive first
carrier center and exclusive end. The base modulation applies to remaining data
carriers. The symbol-timing page shows two transmit windows and an enlarged view
of the usable guard. On **Review and create**, scan the Channel, PLC placement,
Symbol timing and Modulation profile groups. Open **Details** for the exact RF
edges, field origins and individual assignments. Staged removals remain visible
on the review page and require confirmation before Apply.

**Export draft PNM** writes a synthetic modulation profile to a new filename.
**Apply** updates the downstream session. **File → Save** preserves the complete
configuration, including settings outside the PNM format. Reopen the wizard to
edit the saved design. Source and receiver readiness are checked separately.
[Symbol timing and echo protection](../images/workbench/cmts-wizard-symbol-timing.png) ·
[Pilot and PLC allocation](../images/workbench/cmts-wizard-pilot-allocation.png) ·
[Wizard design and validation](../development/features/downstream-cmts-wizard/design.md)

The dark example shows a 1024-QAM span within a 256-QAM base profile. The
compact light example uses a 50 kHz grid and an explicit PLC group center.
[25 kHz mixed profile](../images/workbench/cmts-wizard-review-dark.png) ·
[50 kHz uniform profile](../images/workbench/cmts-wizard-review-light.png)
