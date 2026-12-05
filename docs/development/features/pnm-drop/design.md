# Incremental Workbench measurement import

[Architecture](../../../architecture.md#incremental-pnm-file-admission) ·
[REQ-PNM-DROP-01](../../../requirements.md#req-pnm-drop-01) ·
[WB-PNM-DROP-01](../../checklist.md#task-wb-pnm-drop-01)

## Ownership and transaction

The shared QML shell targets external local file URLs over the selected canvas.
The native file coordinator captures the direction, project revision and accepted
owners at dispatch. File/New is optional. Explicit Open, update restore and
the one-active-run gate retain precedence. A batch has one worker and one
guarded publication. Received → Decoding → Classified → Validating terminates
in Accepted or Rejected for each member. A decode failure may terminate before
classification. Cancellation before publication discards all candidates. After
publication, compatible members remain even when siblings fail. Rejected
updates require an explicit new drop. Sort UCD/profile and initial banks before
dependent sources, then by capture epoch and original input order. Apply
existing per-file, collection-count, original-byte and presentation limits
before retaining payloads. No filenames select a decoder.

Downstream uses CaptureLoader and the existing profile and measurement sections.
Retain each original, compare available device, channel, grid origin, spacing,
coverage and capture times against the applicable editor tolerance. An absent
identity supplies no association evidence. Multiple distinct observations at
the same epoch need explicit selection. Keep an already selected profile,
playback order and manual settings on incremental edits. A missing source,
modulation profile or timing setting remains visible to normal readiness checks.

Upstream uses the UCD, RxMER and PreEqCapture decoders for observation and
MeasuredExperiment for executable association. An interface index and UCID have
different meanings. A UCD's management destination supplies no CM identity.
An applied bank is an observation of transmit correction C. A later snapshot
is independently observed. It supplies no activation symbol. LastUpdate and
ranging commands require the actual base, explicit operation, probe, successful
application and ordered activation from the source plan. Raw command arrival
cannot change a bank. Validate multipart and repeat handling through the
existing ranging owner. A measured-plan delivery must identify the same
previously admitted initial bytes before activating updates. Source documents
and raw binary hashes retain their distinct meanings.

The file coordinator reports filename, detected type, category, field, observed
and incoming values when known. The dialog pairs the field with its original key,
compares Workbench and dropped values side by side, and omits absent evidence. A mixed
batch shows the accepted count and position among rejected files. Its actions stay
visible while long filenames or diagnostics can scroll inside the dialog. Remove and Cancel leave committed siblings
intact. Restart requires confirmation and the existing dirty decision for the
originating direction. The passive upstream inventory must survive Save/Open
and must never grant execution readiness by itself. Restore/open and ordinary
editor changes invalidate queued candidates. The other direction is independent.

## Verification

Exercise content/format errors, DS identity, exact grids, distinct epochs,
reverse order, profiles and duplicates; US absent associations, applied and
LastUpdate, wrong base/probe, multipart, snapshots and incomplete configuration.
Exercise mixed batches, rejection, cancellation, stale edits, save/reopen, real
native file URLs including Unicode, untouched sibling direction and no Start.
Inspect native screenshots on Linux in dark/light and compact layouts. Record
Windows separately. [Execution evidence](validation.md).

## Source and test owners

| Responsibility | Owner | Verification |
| --- | --- | --- |
| Classify binary or JSON contents and check identities, physical grids and update lineage | [Rust classifier](../../../../crates/pnm-input/src/admission/classify.rs), [Rust association](../../../../crates/pnm-input/src/admission/validate.rs) | [Compatible and incompatible captures](../../../../crates/pnm-input/tests/drop_admission.rs) |
| Retain and verify original deliveries on reopen | [Inspection project](../../../../crates/pnm-input/src/project/measurements.rs) | [Installed Python project consumer](../../../../bindings/python/tests/test_project.py), Rust admission tests above |
| Apply accepted members to one idle session | [Qt batch worker](../../../../apps/qt/src/bridge/workbench_file/drop_batch.rs), [publication](../../../../apps/qt/src/bridge/workbench_file/drops.rs), [downstream editor sections](../../../../apps/qt/src/bridge/workbench_file/drop_downstream.rs), [upstream inspection project](../../../../apps/qt/src/upstream/workbench/drop_inputs.rs) | [Native worker and isolation tests](../../../../apps/qt/src/bridge/workbench_file/drops/tests.rs) |
| Report admission and recover from a rejected file | [Shared drop target](../../../../apps/qt/qml/shell/MeasurementDropArea.qml), [comparison dialog](../../../../apps/qt/qml/shell/MeasurementImportDialog.qml) | [QML wide and narrow interaction tests](../../../../apps/qt/tests/shell/tst_measurement_import.qml), [desktop evidence](validation.md) |
