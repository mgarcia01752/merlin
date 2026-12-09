# UI-DOC-01: Current native user-guide captures

Audit every screenshot in the maintained user guides against the current built
Qt workbench. Replace obsolete native captures using the actual dark Ubuntu VM
application and curated example workbenches. Keep capture states explicit: ready
configuration, completed simulation, single/multiple measurements and local TX
preview. Do not present mockups or old layouts as the current interface.

Remove historical proposal links from user guides; preserve separately labeled
design evidence in development records. Consolidate duplicate overview captures
where one current screenshot is sufficient. Reconcile nearby stale instructions
with visible current controls, especially saved workbench support.

This task changes documentation and PNG assets only. The existing executable is
current; no compilation or signal-processing tests are needed. Verify image
integrity, documentation links, actual captured states and diff whitespace.

The [3 December 2026 PNG audit](2026-12-03-png-audit.md) covers the unified
workbench, the shared Open workflow, the README gallery and all tracked PNGs.
It identifies the current guide images and the original captures kept as evidence.

When a Qt change alters a visible control, layout or result, check the README
and guide images that show that view as part of the change. Reproduce the
documented state with its example, inspect the rendered replacement and update
the caption. Reuse one image where two guides show the same state. If an
acceptance receipt pins the old bytes, give the current guide image its own
filename and keep the receipt's original available.

## README workspace images

[UI-DOC-01](../../checklist.md#task-ui-doc-01) covers both directions. Refresh the downstream and upstream overviews together whenever the startup canvas or shared controls change. Reuse the existing image paths across the README and user guides.

- [x] Downstream. Open the [single-capture project](../../../../examples/workbench/downstream/single/workbench.merlin.json) and check the selected tab, CMTS Transmitter, CM Receiver and downstream-ready footer. [Current PNG](../../../images/workbench/unified-downstream-dark.png)
- [x] Upstream. Open the [50 kHz full-width project](../../../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json) and check the selected tab, CM Transmitter, CMTS Receiver, IUC and MAP blocks and upstream-ready footer. [Current PNG](../../../images/workbench/unified-upstream-dark.png)

Executed: `apps/qt/target/release/merlin-qt --workbench FILE --execution-review DIRECTION-startup-footer-dark PNG` — exit 0 — both configured startup scenarios passed and produced 1600×900 native screenshots. Both exited successfully with Start enabled. Visual inspection confirmed the direction-specific signal paths and matching Plan / Progress, Configure WorkBench and Simulation Setup controls.

## Historical design material

These are proposals, not screenshots of the current application:

- [DPD mockup](../../../images/workbench/dpd-design-dark.png)
- [PRBS-TX proposal](../../../images/workbench/prbs-tx-design.html)
- [SA timing proposal](../../../images/workbench/sa-timing-proposal-dark.png)
- [Transmitter proposal](../../../images/workbench/transmitter-workbench-proposal.html)

## Completed review

Reviewed all 32 unique native screenshots embedded in the user guides.
Refreshed 28 using the running Ubuntu Qt application; retained the four current
TX SA captures showing the recently implemented radio controls, metadata overlay,
footer actions and cable grid. Removed six obsolete/duplicate PNGs and their
references. Historical mockups are linked only from development records.
Numerical signal-processing plots remain illustrations of their documented
analyses, not desktop screenshots.

Captured accepted single and multi-RxMER example inputs, staged flat response
without applying it, exact-byte file source without applying it, completed
single-example receiver results and TX instruments. The completed baseline run
compared 1,223,952 bits with zero errors; the average stress example produced
1,424 bit errors. Neither outcome is an assertion about arbitrary inputs.
Restored the accepted single example at handoff; no examples or user input files
were saved or modified. Native Open was captured at the curated examples root.

Corrected outdated Open/Save, profile-import and source run-integration wording.
The architecture's current ownership and lifecycle contracts remain unchanged.
All user-guide relative links and image integrity checks pass; deleted asset
names have no remaining maintained references, and diff whitespace passes.
No source changed and no build or automated simulation suite was run.

| Screenshot | Audit outcome |
| --- | --- |
| [about-dark.png](../../../images/workbench/about-dark.png) | Refreshed native capture |
| [channel-inputs-ready-dark.png](../../../images/workbench/channel-inputs-ready-dark.png) | Refreshed native capture |
| [channel-response-capture-dark.png](../../../images/workbench/channel-response-capture-dark.png) | Refreshed native capture |
| [channel-response-flat-dark.png](../../../images/workbench/channel-response-flat-dark.png) | Refreshed native capture |
| [dpd-input-dark.png](../../../images/workbench/dpd-input-dark.png) | Refreshed native capture |
| [measurement-mouse-zoom-dark.png](../../../images/workbench/measurement-mouse-zoom-dark.png) | Refreshed native capture |
| [ofdm-settings-dark.png](../../../images/workbench/ofdm-settings-dark.png) | Refreshed native capture |
| [open-examples-native-dark.png](../../../images/workbench/open-examples-native-dark.png) | Refreshed native capture |
| [prbs-tx-dark.png](../../../images/workbench/prbs-tx-dark.png) | Refreshed native capture |
| [prbs-tx-file-dark.png](../../../images/workbench/prbs-tx-file-dark.png) | Refreshed native capture |
| [receiver-configuration-dark.png](../../../images/workbench/receiver-configuration-dark.png) | Refreshed native capture |
| [receiver-fec-dark.png](../../../images/workbench/receiver-fec-dark.png) | Refreshed native capture |
| [receiver-qam-ncp-dark.png](../../../images/workbench/receiver-qam-ncp-dark.png) | Refreshed native capture |
| [receiver-response-dark.png](../../../images/workbench/receiver-response-dark.png) | Refreshed native capture |
| [slicer-confidence-dark.png](../../../images/workbench/slicer-confidence-dark.png) | Updated RX-LLR-02 UI; illustrative fixture, not field measurements. |
| [receiver-spectrum-dark.png](../../../images/workbench/receiver-spectrum-dark.png) | Refreshed native capture |
| [receiver-workbench-dark.png](../../../images/workbench/receiver-workbench-dark.png) | Refreshed native capture |
| [rxmer-interpolation-dark.png](../../../images/workbench/rxmer-interpolation-dark.png) | Refreshed native capture |
| [rxmer-single-dark.png](https://github.com/mgarcia01752/merlin/blob/891257463d871f929c68756ff66da34abf780b5c/docs/images/workbench/rxmer-single-dark.png) | Refreshed native capture |
| [sa-mouse-zoom-dark.png](../../../images/workbench/sa-mouse-zoom-dark.png) | Current native capture retained |
| [sa-tx-baseband-dark.png](../../../images/workbench/sa-tx-baseband-dark.png) | Current native capture retained |
| [sa-tx-mapped-dark.png](../../../images/workbench/sa-tx-mapped-dark.png) | Current native capture retained |
| [settings-global-dark.png](../../../images/workbench/settings-global-dark.png) | Refreshed native capture |
| [transmitter-message-bytes-dark.png](../../../images/workbench/transmitter-message-bytes-dark.png) | Refreshed native capture |
| [transmitter-messages-dark.png](../../../images/workbench/transmitter-messages-dark.png) | Refreshed native capture |
| [transmitter-output-sa-dark.png](https://github.com/mgarcia01752/merlin/blob/891257463d871f929c68756ff66da34abf780b5c/docs/images/workbench/transmitter-output-sa-dark.png) | Current native capture retained |
| [receiver-qam-mer-dark.png](../../../images/workbench/receiver-qam-mer-dark.png) | Paired receiver view replaces the retired TX thumbnail |
| [transmitter-stage-dark.png](../../../images/workbench/transmitter-stage-dark.png) | Refreshed native capture |
| [transmitter-workbench-dark.png](../../../images/workbench/transmitter-workbench-dark.png) | Refreshed native capture |
| [verification-results-dark.png](../../../images/workbench/verification-results-dark.png) | Refreshed native capture |
| [workbench-header-dark.png](https://github.com/mgarcia01752/merlin/blob/891257463d871f929c68756ff66da34abf780b5c/docs/images/workbench/workbench-header-dark.png) | Refreshed native capture |
| [workbench-multi-rxmer-dark.png](https://github.com/mgarcia01752/merlin/blob/891257463d871f929c68756ff66da34abf780b5c/docs/images/workbench/workbench-multi-rxmer-dark.png) | Refreshed native capture |

## UI-DOC-02: Audit all tracked PNGs and refresh stale UI captures

Audit all 99 tracked PNG assets, including the 82 workbench files, against the
current Qt interface. Refresh outdated spectrum/timing, QAM/MER, RxMER/PLC and
About captures from the built native application; specifically include
sa-tx-mapped-dark.png and sa-mouse-zoom-dark.png. Keep actual scientific plots
and clearly labeled historical design illustrations separate from native UI.
Remove unused obsolete screenshots, reconcile references, and retain still-current
shared assets instead of manufacturing different data for an unchanged window.
Check any existing light-theme variants too; the current tracked inventory has
light branding PNGs but no published light-theme native UI screenshots.

Stage captures/automation under ignored local/png-refresh, preserve example/input
files and capture native pixels without recoloring or UI mockups. Record one
audit outcome per PNG and validate image integrity, maintained links and diff
whitespace. This task does not change scientific code or authorize commit/push.

### Completed audit

See the [per-file PNG audit](png-audit.md) for all 99 original assets,
including refreshed native screenshots, retained light branding, historical
proposals, removed unused images and validation evidence.

## UI-DOC-03: receiver-mode and Designer documentation refresh

Audit current receiver-mode and Designer guides against the latest native
release executable. Replace the stale general Receiver Configuration screenshot
with the current three-mode dropdown, add a native dropdown view where useful,
and retain already-current MCE/Designer captures. Correct nearby text describing
the visible capture state; link the new designed-input Rust/Python examples.
Use the actual dark VM with disposable draft settings and close only the owned
review process without saving any WB. No UI/core changes or rebuild are needed.
Validate screenshot rendering, image integrity, guide links and documentation
consistency; record the bounded audit outcome without claiming all images were
recaptured or other operating systems tested.

### UI-DOC-03 validation

Replaced the stale general receiver image and added the native three-mode menu
crop. Visually inspected the supplied dialog, mode menu, existing MCE dialog
and four Designer/control/save screenshots. All 100 tracked/new PNGs passed
integrity checks; 441 relative links in changed documents resolved (0.10s
combined automated validation). Generated integration guide remains current and
diff whitespace passes. Corrected the Designer caption and linked the custom
input workflow from Designer, Rust/Python and central documentation.
The owned native review process was closed without saving a WB. Architecture
was reviewed; documentation/assets change no ownership or contracts, so no
architecture edit or simulation/Qt test rerun is required. Windows appearance
and other unrelated screenshots were not revalidated at runtime.
