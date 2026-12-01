# IUC Designer initial review evidence

> **Superseded on December 1, 2026.** The [simplified OFDMA plan](../simplified-ofdma/design.md) replaces this proposal. The following text records the earlier review. Its pending approvals and six designer tasks are retired. The source audit and native baseline captures remain historical evidence.

Milestone: **IUC-UI-01 — source mapping and design review**.
Status: **review prepared; user approval pending; milestone unchecked**.
Date: December 1, 2026. Base: master `546f6563a965ddaf5835dbc34108adcb1874fc31`.

The [design](design.md), [request](request.md) and
[visual checkpoint contract](visual-review.md) precede implementation. The
[official checklist](../../checklist.md#task-iuc-ui-01) owns completion. No new
profile operation, candidate worker or graphical designer has been implemented.

## Source inspection

Reviewed the existing profile/UCD/grant generic dialogs, exact-string draft
transport and frozen-index merge/worker, accepted configuration summaries,
resource-grid Rust observer/projection, QML bounded grid/navigation and tests.
Reviewed public `Simulation` admission/document/options/observations/grid APIs,
the source configuration/schema, UCD group/slot projection, complete example
documents, current user guides, Qt draft/grid tests and Rust/native grid parity
owners. The design records exact current/editable/inspection-only source fields,
reuse decisions and demonstrated gaps.

The two workbench companion configuration files match the CLI copies byte for
byte. Source-document SHA-256:

- 25 kHz: `782df1978cb08f140af70a6d2aa878b46877ba43baef530633f0e4f332bc2ac4`.
- 50 kHz: `499d7d8109e1ef91efc3615994374cee19779e365d7b004abc838eabd30652e0`.

Key findings: source loading is bits/cell; zero loading is not QPSK; group count
is `1 + additional_minislots`; total coverage is exact; physical starts come
from the native slot map; pilot-family validation spans the configured inventory.
The accepted-only grid lacks source group/unused-band/edit-choice metadata.
Existing public operations can admit/inspect isolated candidates. The generic
edit worker takes the accepted controller and cannot serve as an unchanged
passive-preview worker. The Designer must retain separately accepted runtime
overrides using the existing edited-document preparation path. Measured scalar
editing remains unsupported/read-only.

## Actual rendered baseline and inspection

Both screenshots use the existing optimized **MERLIN 0.5.1** Qt executable,
not a mockup, test-only QML replacement or fabricated data. Executable SHA-256:
`e2feb9d24018ade20457af1234f7ef27f68ec2e43f48a1bac1ce3ca5ebe4bb26`.
Each owned process opens its original saved workbench through `--workbench`,
then receives real pointer events on IUC / Burst Profiles. No setting is edited,
no simulation starts and no original input is overwritten.

The existing VM desktop is smaller than the requested capture size. A
process-owned nested Xephyr X11 desktop provides **1600×900** without changing
the user's desktop resolution/settings. Qt/QML renders the real application
with its pinned local Qt 6.8.3 SDK and software scenegraph. The capture is the
unaltered native Main window at exactly 1600×900 pixels. This proves ordinary
fixed-resolution rendering; it does not prove GPU, Windows or high-DPI behavior.

PNG paths (local-only artifacts, intentionally not shipped Markdown links):

```text
docs/development/local/ui-review/iuc-ui-01-current-profiles-25khz.png
docs/development/local/ui-review/iuc-ui-01-current-profiles-50khz.png
```

The same folder holds workbench-only captures and per-numerology receipts/logs.
Each receipt records exact workbench/executable/image hashes and dimensions.
Agent inspection of both PNGs confirms the dark theme, readable source labels,
real selected IUC 5, real 25 kHz 4/8/3 and zero/zero group fields, and real 50 kHz
4/1/7 and IUC-13 fields. The lower-right Apply/Cancel controls are visible; Apply
is correctly disabled for an unchanged draft. No clipping of the visible footer
or out-of-window popup is observed. Additional fields require vertical scrolling.

Known differences from the proposed design: these are still the existing narrow
700×650 numeric forms, with unused surrounding desktop space, long repeated
labels and no full-channel overview, coloured group strip, selected-group editor,
embedded grid, summary or validation/diff workspace. Those are the proposed
IUC-UI-02 and later deliverables. These baseline PNGs are **not visual acceptance
of the new designer**. Future high-DPI/narrow/light checks remain mandatory.

## Executed versus pending validation

Executed review checks are recorded in local `iuc-ui-01-review-checks.json`:
exact instruction-source copy, source/CLI byte identity and native baseline PNG
dimensions/hashes, added local links/fragments, task/requirement/architecture
backlinks, sequential task dependencies, preservation of completed checklist
entries and unchanged implementation/example files. Existing targeted Qt draft
and grid test results are recorded there separately from the proposed new tests.

Results: **22 existing draft tests and 6 existing grid tests passed**, with no
failures. Integration traceability and 114 new/feature Markdown references pass.
All 388 previously completed checklist entries are preserved exactly. Eight
new requirements and six open tasks have unique identifiers, valid architecture
links, matching requirement/task backlinks and sequential dependencies. Both
final 1600×900 baseline PNGs were inspected after capture; the private receipts
record their hashes and requested ordinary display scale separately from the
still-pending high-DPI acceptance.

No implementation changed, so a new release build, Clippy/format pass, Python
wheel rebuild, full workspace/CLI/scientific rerun or packaging/release gate is
not required for this planning checkpoint. The unchanged current executable is
used directly. Existing scientific reference vectors and acceptance gates are
preserved, not recreated or reported as newly passed. No system installation,
repository commit/push/release, GPU/Windows/hosted check or new API acceptance is
claimed.

User approval remains pending. **Do not start IUC-UI-02 until this design review
is approved.** At each later milestone, build the implementation, inspect its
actual PNGs and obtain a new review approval before proceeding.
