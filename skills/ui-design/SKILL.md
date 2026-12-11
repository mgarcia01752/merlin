---
name: ui-design
description: Apply MERLIN desktop UI conventions when creating or reviewing Qt dialogs, editor actions and workbench layouts.
---

# MERLIN UI design

Keep it simple (KIS): use short, familiar action labels and remove redundant
words when the window title already supplies context.

Display structured data as labelled fields, tables or charts. Show raw JSON only when the user explicitly requests a JSON view or editor. Preserve missing values, units and exact identifiers.

For read-only summaries, instrument reports and configuration reviews, group
related values under short headings. Align
labels with their values and units in a grid. Give each related count, rate and duration its own cell. Use side-by-side groups where width allows,
and stack groups on narrow screens. Give the primary graph the available width.
Move provenance and long record lists into a Details view. Keep destructive
changes and their confirmation visible before Apply. Inspect native compact and
desktop screenshots for cramped text, unused space and footer visibility.

For every editable DS or US frequency allocation, offer **MHz, kHz and Hz**.
Use the shared frequency unit picker for scalar editors, fixed choices and
interval tables. Preserve the exact physical allocation on a unit change and
label read-only frequencies. Follow [REQ-UI-FREQ-UNITS-01](../../docs/requirements.md#req-ui-freq-units-01).

For editors that apply a draft, use `ApplyCancelFooter`: exactly **Apply** then
**Cancel**, left to right, in one aligned row at the lower right. Give both
buttons equal width and height, consistent spacing and matching edge margins.
Inset dialog footer buttons from the outer left, right and bottom edges by
the shared `theme.dialogFooterInset` (10 logical pixels). Apply the same
inset to wizard navigation and secondary corner actions. Set the inset on
the footer container so it also reserves space at the minimum window size.
Verify the outer button bounds in compact and scaled layouts.
Keep secondary actions to the left; never put Apply inside the form while Cancel
is in a separate footer. Do not rely on platform button-role ordering.

Apply preserves validation and accepts the draft; Cancel and the title X dismiss
without applying, preserving each editor's cleanup. Read-only windows retain
Close. Keep keyboard access and disabled states intact.

Follow the broader UI rules in [coding-style](../coding-style/SKILL.md), including
per-window QML files, symmetry, native file pickers and current dark user-guide
screenshots. Review existing Apply buttons when changing this shared pattern.

## Numerical configuration

Use `ConfigurationHeader` and `ConfigurationRow` for scalar settings in both
directions. Present **Parameter**, **Value**, and **Unit**. Put a shared preset
selector above the fields it governs. Wrap long labels. Use the existing
fixed-choice control or free-entry widget with its original precision, focus,
error handling and native draft binding. For repeated records, align property
columns and preserve row identity and the available editing and ordering actions.
Use units and choice catalogs from their existing owners. Verify the real
application in both themes at desktop size and at the supported minimum or a
scaled display.

## Required action-button style

Use `apps/qt/qml/shared/components/WorkbenchActionButton.qml` for ordinary action
buttons in every frame: inputs, workbenches, instruments, settings and About.
Reuse its rounded corners, theme colors, sizing, padding and hover/pressed/focus/
disabled states; do not introduce plain `Button` controls or copied decorations
for actions. Use the regular size by default, with equal dimensions for peer
actions and consistent spacing. Use the shared compact variant only for dense
symbol controls or the fixed-size menu update chip.

`WorkbenchDialog` supplies styled standard Close/Yes/Cancel buttons. Draft
editors use `ApplyCancelFooter` with the owning theme and preserve Apply then
Cancel. Keep existing signal handlers, button roles, shortcuts, focus behavior,
validation and disabled guards. Never make appearance changes alter accepted
settings. Native OS file pickers retain their native buttons.

Diagram blocks, TP circles, stage symbols, tree disclosures, tabs and selection
controls retain their distinct functional shapes. Profile/carrier toggle buttons
reuse the action base while retaining checked state and legend colors. The
Update chip retains its green identity and menu size. Ordinary instrument action
chips use the shared style rather than the stage decoration. Verify dark/light,
keyboard and disabled states, narrow layouts and native screenshots after a
migration; update the relevant user guides.

## Folder-style page tabs

Page navigation uses folder-style tabs. Label the direction tabs **Downstream**
and **Upstream**, without OFDM/OFDMA suffixes. Give each tab rounded upper
corners and a shared baseline at the top of its content panel. The selected tab
must visually join the panel,
with a continuous surface and no separating bottom border; inactive tabs recede
behind that edge. Do not render page tabs as detached action buttons, pills or
segmented buttons, or apply `WorkbenchActionButton` styling to them.

Preserve tab selection, keyboard navigation, visible focus and independent page
state. Use shared theme colors and sizing; verify the connected-tab appearance
in both themes and narrow layouts when implementing or changing these controls.

## Technical terms and definitions

When adding or changing technical UI/status wording, update the existing
[terminology guide](../../docs/user/terminology.md) with a short plain-language
definition and link to the relevant user guide. Reuse About → Terminology; do
not create competing glossaries. Explain what the user observes and distinguish
simulated duration, symbol counts and wall elapsed time. For example, document
interleaver drain and how depth changes its tail without promising proportional
wall runtime. Trace implementation-specific numbers to code; do not label them
as specification requirements without specification evidence.

Within each terminology section, keep term entries in ascending alphanumeric
order by their displayed term, ignoring case and comparing digit groups
numerically (2 before 10). Preserve section groupings, definitions and links
when sorting; insert new terms in their sorted position.

## Workbench error popups

Report an action or validation failure in a dismissible, themed error popup. Name
the action and give the engineer a concrete way to correct the input when the
backend identifies the cause. Keep the entered value, unit and last accepted
settings. Give the popup keyboard focus and return focus to the editor on dismissal.
Keep the run controls and current operational status on the main frame. Present an error once
per failed action, including asynchronous validation. Polling must not reopen a
dismissed error, and the frame must not repeat its message. Test dismissal,
retrying the same input and applying a corrected value.

## Simulation results belong in drill-in windows

Keep the primary workbench for configuration, run actions and current activity.
During a run, update the compact status and elapsed clock on the regular poll.
Budget whole fields at the actual font and maximum counter width before Start.
Use a middle dot between fields and reserve a continuation line at narrow widths.
Keep the action buttons and canvas steady as counts grow. Put detailed counters in Plan / Progress.
Use separate labelled lights on the PRBS blocks for transmitted and recovered meaningful bits.
Derive each pulse from a fresh worker counter increase and clear it on pause or stop.
Preserve the active counters during pause and clear them on terminal or tab change.
Keep accepted block LEDs stable while a worker holds the simulation. Show independent
verification outcomes, terminal counters, charts and calculated allocation in drill-ins. A details button opens a separate, dismissible popup. Preview opens
the plan there. Apply accepts the draft without opening the results. Read the existing
backend report on demand and keep each view scoped to its direction and session.
PRBS-RX owns independent recovery and FEC owns decoder detail. Verify that closing
and reopening a view preserves the report and that switching direction clears stale data.

## Contextual help and optional chart details

Known warning/error states must provide actionable hover and keyboard-focus
help, linked by stable diagnostic code to the shared
[help catalog](../../resources/help/diagnostics.json) and bundled
[FAQ](../../docs/user/faq.md). Preserve the original diagnostic in the popup or its help details; unknown
errors must not receive guessed advice. Support click and Enter/Space/F1
access to offline details through About → FAQ. Compute context and valid
recommendations in Rust from the actual accepted settings, including boundary
and UI-limit checks. Help must never alter validation or apply settings.

Keep optional acquisition metadata outside the plotting area, below its axes.
Provide a simple Details checkbox to hide it without changing data, warnings,
power readings or navigation. Test placement, hiding and keyboard access.

## Required button and dropdown labels and About layout

Use plain text for button, dropdown and menu-item labels. Omit ellipses in
all forms, including `…`, `...` and `[...]`, even for actions that open a
dialog or file picker. Use short labels such as **CMTS Wizard**, **Open** and
**Save As**. Preserve existing keyboard shortcuts and actions. This rule
applies to action labels. Progress messages may indicate ongoing activity.

About contains product/icon/version, concise purpose and matching rounded
Project on GitHub, Report Issue and Check For Updates buttons. Manual updates
start there; keep the green automatic Update chip in the main menu row. Report
Issue opens the fixed project issue form, never automatically submits content.
Keep license/acknowledgement lists and standalone/implementation descriptions
out of About; retain all required bundled licenses and notices in distribution.

## Icons on themed surfaces

Use transparent backgrounds for logos and icons placed directly on themed
surfaces. They should blend into dark and light modes without a visible image
rectangle, halo or unintended border. Preserve the artwork and its intended
proportions; check the actual rendered result in both themes. Intentional
instrument cards, badges and diagram blocks retain their functional backgrounds.
Keep symbol-color legends inside their owning analyzer, not repeated on the
parent workbench.

Maintain the [desktop debug inventory](../../docs/development/debugging.md)
whenever introducing or changing debug switches, logging controls or their
visible UI behavior. Normal UI keeps timing diagnostics out of the loading view.

## Global tooltip delay

Every wizard parameter needs concise help on its label and editor, including units,
advanced fields and repeated records. Explain its purpose and how it affects the
configuration. Expose the same meaning to keyboard and accessibility users.

Every MERLIN mouse-over tooltip waits **one second** before appearing. The
single timing definition is `tooltipDelayMs` in `apps/qt/qml/shared/theme/Theme.qml`.
Bind attached tooltips with `ToolTip.delay: theme.tooltipDelayMs`; explicit
`ToolTip` objects bind `delay` to their owning theme. Shared action buttons
supply this default as well. Never duplicate a numeric delay in a view or add
independent hover timers. Preserve existing keyboard-focus help and accessible
descriptions; focus-triggered tooltip popups use the same delay. Click/F1 help
stays immediate. Leaving the trigger cancels the pending tooltip through Qt's
normal visibility handling. Require a continuous one-second dwell on the same
control; re-entry restarts the full delay. Use `visualFocus` for keyboard help,
where supported, or check keyboard focus reasons on text inputs. Labels and
custom items must take keyboard focus only if their tooltip uses `activeFocus`.
Mouse-click focus must not keep a hover tooltip pending
after the pointer leaves. Apply this to all new and existing application
views, charts, labels and controls; native OS dialogs retain platform behavior.

## Saved workbenches and headless APIs

When changing persisted workbench settings, JSON schemas or embedded data
(including RxMER Designer recipes), apply the
[public-API saved-workbench contract](../public-api/SKILL.md#saved-workbench-compatibility).
UI-saved simulations must also load and run through the Rust and Python APIs
without manual conversion. Include both API compatibility checks alongside the
applicable UI checks; keep scientific reconstruction in shared Rust code.

## Update failure reporting

On update errors, offer an explicit Report Issue action. Rust owns bounded log
reading, encoding handling and user-profile-path redaction. Qt copies the report
only on a click and opens the fixed repository issue form; never auto-submit,
put logs in URLs, or include captures/workbench contents. Explain paste/review/
submit steps, handle absent logs and browser failure, and preserve recovery.
Use native path components for installer arguments; test Windows mixed-separator
paths, not just paths already containing backslashes. A passing MSI lifecycle
check does not establish interactive UAC updater verification.

## BER display notation

Unless explicitly requested otherwise, display every bit error ratio (BER) in
scientific notation (for example `5.314e-4`), using three decimal places in the
mantissa. Display exact zero as `0` and missing results as unavailable, never as
zero. This is presentation formatting only: preserve the full underlying numeric
value in Rust, API results, saved data and machine-readable exports. Do not round
or replace stored values with formatted strings.

## Measurement-display acceptance

For the upstream UCD, IUC and MAP views, preserve physical bin identities through
zoom, pan and selection. Show a frequency label only when the accepted session supplies
its RF axis. Keep the inspected IUC visible alongside the scheduled IUC and label
viewport counts, full-frame capacity and base-grant capacity by scope. Choose
actual 25/50 kHz inputs from the
[graphical review cases](../../docs/development/features/simplified-ofdma/graphical-oracles.md)
and inspect the rendered Qt views in both themes.

Before adding a renderer, identify the measured/derived quantity, source, units,
grid, missing-data semantics and numerical owner. Reuse shared chart navigation
and bounded Rust viewports. Retain original indices through display reduction,
do not connect across missing samples, and do not infer special carrier bands
without trusted metadata. Reject incompatible grids instead of silently aligning
them. Group devices/channels and order capture playback from decoded identity and
timestamps, not filenames.

State whether averaging applies to complex coefficients, magnitude, power, phase
or a derived metric; these operations need not commute. Labels and exports reflect
the existing Rust calculation. Appearance and theme changes must preserve accepted
values, stored precision, RNG state and results. Preserve range across metric
changes on the same grid when meaningful, and reset stale ranges on source changes.

Downstream Spectrum Analyzer views, including RX FFT Bin Power, use the shared
PLC band whenever the frozen observation supplies a PLC location. Project the
first and last PLC carrier centers onto the current trace grid and clip to the
viewport. Leave the band absent on upstream and when PLC is unavailable or
outside the view. [Spectrum Analyzer contract](../../docs/requirements.md#ds-sa-plc-01).

Frequency plots retain pointer zoom, drag range selection and Full Span under the
existing navigation contract. I/Q views need equal axis scale and a density legend
when showing density; histograms label bins/counts and tables label units/scope.
Do not impose frequency interaction on unrelated data or describe coefficient
scatter as received symbols. Test actual pointer/keyboard events and viewport
behavior, not only direct signal invocation.

Native checks use the freshly built executable and current VM DISPLAY/XAUTHORITY,
covering narrow/long views, theme states, focus, disabled controls and real scrollbar
dragging. Verify theme propagation into popups/overlays and reopen after busy states.
If a styled footer action exists but is invisible, inspect model membership and
visual-parent/window attachment before making a narrowly justified correction.
Do not replace every footer or accept a passing retry as complete validation.

## Desktop artwork consumers

When artwork changes, inspect exterior alpha separately from intentional filled
interiors. Preserve the reviewed master and use the existing conversion owner;
check generated sizes over contrasting backgrounds for clipping and halos.
Trace the actual file selected by the executable, installed launcher/shortcut,
package-manager listing and installer. Embedded artwork does not establish that
an installed shell uses the same asset.

Record source/generated/installed asset identities and native observation separately.
Investigate caches, active/hover tiles and session state before changing correct
artwork; do not overwrite installed assets, alter global styling or restart a user
session without authorization. Unavailable installed-platform checks remain pending.
These criteria govern future affected work; they do not authorize UI or installer
changes during documentation planning.
