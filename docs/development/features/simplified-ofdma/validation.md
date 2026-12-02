# Simplified OFDMA milestone evidence

## M0 and M1 review

On December 1, 2026, the lead reviewed `master` at
`546f6563a965ddaf5835dbc34108adcb1874fc31`. A read-only remote query
(`git ls-remote origin refs/heads/master`) returned that same SHA. The index
was empty. The only pending work was the previous manual-designer proposal in
five canonical/index documents and four feature files. Seventeen detached
worktrees were listed alongside the primary checkout and left in place. The
[archived draft](../upstream-burst-profile-designer/retired-baseline.md)
preserves its proposed requirements, acceptance conditions and anchors.
The [original new request](request.md) matches the supplied attachment.

Three agents worked on M0/M1, including the lead. The specification reviewer
owned [compliance.md](compliance.md). The example/QA reviewer owned the
[inventory](examples.json) and [compatibility evidence](compatibility.md), then
reviewed Qt source routing, saved projects and packaging read-only. The lead
inspected the Rust engine, CLI, Python and Qt owners, reconciled those findings
and authored the canonical planning changes. The disjoint document assignments
used the existing checkout. No implementation branches or duplicate builds
were needed.

| Milestone | Executed review and result | Scope of lead acceptance |
| --- | --- | --- |
| <a id="executed-ofcfg-m0"></a>OFCFG-M0 | Compared working tree, index, local history and remote tip. Checked current public and Qt entry points. Independent enumeration covered all 60 tracked files in the three upstream example directories. Three canonical CLI runs and two measured plans recovered with zero errors. Four saved projects passed native Qt admission and installed-Python reopen/run. Both CLI execution paths rejected the controls-only fixture as expected. All 20 raw inspections succeeded. Rust/Python output agreed across eight generator runs. | Current code, historical UI captures, example baseline and disjoint owners. Two stale README records remain in the M4 work list. [Detailed results and product fingerprints](compatibility.md#executed-m0-checks). |
| <a id="executed-ofcfg-m1"></a>OFCFG-M1 | Reconciled 3.1 PHY I20, MULPI I25 and 4.0 PHY I07. Registered the exact 4.0 MULPI I09 source gap. The later I10 document is supplemental. Independently checked the published Table 31 group bytes, both center/edge vectors and the 56-slot mixed profile at both spacings. The user confirmed center selection, lower inclusive and upper exclusive. Reviewed new requirements, reciprocal task/architecture links, historical status and future ownership. | Architecture, requirements, test oracles, future tests and release gates. No new-format or 4.0 MAC runtime support is accepted. [Source register and clause matrix](compliance.md#source-register). |

The repository integration-traceability and feature-documentation validators
passed. A focused reciprocal-link and dependency check covered all ten
requirements and ten tasks. All 388 completed checklist lines from the committed
baseline remained identical. Both original attachments retain their source digests.
An independent integer-Hz enumeration reproduced the two mixed-profile geometry
cases above the native engine, without invoking the proposed builder.

| Completed task | Focused local commit message | Local commit |
| --- | --- | --- |
| OFCFG-M0 | `Documentation: Audit OFDMA inputs (OFCFG-M0)`<br>`- Inventory example loaders and specification evidence`<br>`- Tests: 5 CLI runs, 4 project runs, 20 capture checks` | `8cf9e478fd449cc1d3462ef21c1fb1e63930ec4d` |
| OFCFG-M1 | `Documentation: Define the OFDMA builder plan (OFCFG-M1)`<br>`- Record center bounds and canonical Rust ownership`<br>`- Retire manual UI tasks and define visual checkpoints`<br>`- Tests: traceability, links and mixed-slot oracles` | Commit introducing this record. Retrieve its SHA with `git log -1 --diff-filter=A --format=%H -- docs/development/features/simplified-ofdma/validation.md`. |

The two stale records concern the README byte count/digest in
`examples/workbench/upstream/{ideal-25khz,ideal-50khz}/provenance.json`.
The scientific inputs and all four embedded source/companion identities checked
by the example audit matched. The [post-review package verification](compatibility.md#post-review-package-verification)
records the metadata repair. M4 retains the independent inventory regression.

## M2 contract review

| Milestone | Executed review and result | Scope of acceptance |
| --- | --- | --- |
| <a id="executed-ofcfg-m2"></a>OFCFG-M2 | Reviewed the strict Basic schema, the source of each canonical field, assignment, physical reference planes, API errors and saved-project lineage. Checked both spacings against independent controls and the Table 31 group encoding. Existing canonical runs recovered 46,728 and 21,840 source bits at 25 and 50 kHz with zero errors. | [Contract review evidence](m2-contract.md#contract-review-evidence) and [independent input and rejection vectors](vectors/expectations.json). Runtime Basic admission and schema-4 round trips belong to M3. |

The local review started at `e743fc0de0ac7b896ff83d87582b207aeb7c78ec`.
The [package and hosted-CI record](compatibility.md#post-review-package-verification)
covers the provenance repair. The [Qt Apply record](../unified-qt-workbench/validation.md#saved-policies-through-upstream-apply)
covers the failing and corrected saved-project cases. The optimized Linux Qt
executable also opened all four shipped upstream projects.

| Local regression | Executed result |
| --- | --- |
| Rust upstream configuration, 25/50 kHz waveform, closed loop and resource grid | 42 passed. |
| Downstream capture selection and closed loop | 19 passed. |
| Saved workbenches, edits, association and closed-loop replay | 24 passed. The debug suite ignored its release-only exhaustive case. The separate release run passed all 24 profile executions across 16 saved projects. |
| Native CLI and measured-plan guide | 9 CLI tests passed. Both documented examples ran with a newly built CLI and freshly installed wheel. At 25/50 kHz the plans recovered 4,216/1,976 source bits with zero errors. |
| Installed native parity | First complete discovery ran 225 tests with two skipped and the strict runner rejected it. The missing inputs were Rust Designer outputs and the exhaustive downstream scenario reference. After supplying both, all 225 installed-wheel cases passed with zero skips. The native export inventory passed. The retry reused successful Rust outputs from this review after the initial reference process was interrupted. [Complete runner](../../../../tools/testing/native_api.py) · [Saved scenarios](../workbench-examples/design.md). |
| Local preflight | Package staging 26, vendored PNM 102, release tooling 5, Python tooling 23, Git helpers 55, validation tooling 96 and development tooling 57 passed. Version, source, shell syntax, ShellCheck, formatting and workspace all-target Clippy passed. |
| Isolated cleanup fixtures | Initially two opt-in cache cases retained their candidates because the temporary directory was inside this checkout. Running the same suite with Git discovery bounded at the fixture parent passed all 57, including the real-process and fail-closed cases. The earlier hosted process-inspection denial is a separate environment result. |

## Requirement to evidence matrix

The requirement and checklist links point to the canonical bidirectional mapping.
The official checklist owns completion status. The rows link each implementation
owner to its independent checks and executed evidence. The [local commit record](execution-history.md) preserves messages and their requirement links.

| Architecture | Requirement | Checklist | Code or document owner | Test or independent check | Evidence | Status |
| --- | --- | --- | --- | --- | --- | --- |
| [Ownership](design.md#existing-owners-and-reuse-decisions) | [01](../../../requirements.md#req-ofcfg-01), [07](../../../requirements.md#req-ofcfg-07) | [M0](../../checklist.md#task-ofcfg-m0) | Existing Rust, Qt, Python, CLI, example bundles | Native loaders, controls rejection, raw inspection and bounded runs | [M0 results](validation.md#executed-ofcfg-m0) | Complete for baseline |
| [Architecture](../../../architecture.md#simplified-upstream-ofdma-configuration) | [01](../../../requirements.md#req-ofcfg-01), [02](../../../requirements.md#req-ofcfg-02), [10](../../../requirements.md#req-ofcfg-10) | [M1](../../checklist.md#task-ofcfg-m1) | Canonical architecture, requirements and checklist | Source/owner review, bidirectional mapping, geometry and Table 31 oracles | [M1 results](validation.md#executed-ofcfg-m1) | Complete for planning |
| [Contract](m2-contract.md) | [02](../../../requirements.md#req-ofcfg-02), [03](../../../requirements.md#req-ofcfg-03), [04](../../../requirements.md#req-ofcfg-04), [05](../../../requirements.md#req-ofcfg-05), [06](../../../requirements.md#req-ofcfg-06), [10](../../../requirements.md#req-ofcfg-10) | [M2](../../checklist.md#task-ofcfg-m2) | Basic schema, public API contract and template ledger | Independently authored positive/negative geometry and schema vectors, error/default/lineage review | [M2 results](validation.md#executed-ofcfg-m2) | Complete for contract |
| [Builder](design.md#existing-owners-and-reuse-decisions) | [02](../../../requirements.md#req-ofcfg-02), [03](../../../requirements.md#req-ofcfg-03), [04](../../../requirements.md#req-ofcfg-04), [05](../../../requirements.md#req-ofcfg-05), [06](../../../requirements.md#req-ofcfg-06), [10](../../../requirements.md#req-ofcfg-10) | [M3](../../checklist.md#task-ofcfg-m3) | Native builder, UCD, resources, grant, session and project owners | New conversion and paired public API cases plus configuration_json, grant_plan, upstream_pilots and waveform_loop | [M3 executed results](validation.md#executed-ofcfg-m3) | Complete |
| [Consumers](design.md#existing-owners-and-reuse-decisions) | [06](../../../requirements.md#req-ofcfg-06), [07](../../../requirements.md#req-ofcfg-07) | [M4](../../checklist.md#task-ofcfg-m4) | Example bundles, inventories and package staging | Inventory discovery, all applicable loaders, rejection, Save/Open, measured and executable fixtures | [M4 executed results](validation.md#executed-ofcfg-m4) | Complete |
| [Workspace](design.md#qt-checkpoints) | [02](../../../requirements.md#req-ofcfg-02), [06](../../../requirements.md#req-ofcfg-06), [08](../../../requirements.md#req-ofcfg-08), [09](../../../requirements.md#req-ofcfg-09) | [M5](../../checklist.md#task-ofcfg-m5) | Direction shell, preparation, project write/restore and Basic/Advanced QML | Native dialog/load, atomic Apply, retained effective policies, Qt API boundary, dark/light and error renders | [Visual gates](#later-gates) · [Executed results](validation.md#executed-ofcfg-m5) | Complete |
| [UCD](design.md#qt-checkpoints) | [03](../../../requirements.md#req-ofcfg-03), [08](../../../requirements.md#req-ofcfg-08), [09](../../../requirements.md#req-ofcfg-09) | [M6](../../checklist.md#task-ofcfg-m6) | Typed Rust source spans and Qt frequency view | Full FFT, guard provenance, original indices, pan/zoom, exact centers and edges | [Geometry oracles](design.md#frequency-and-group-acceptance-examples) · [Executed results](validation.md#executed-ofcfg-m6) | Complete |
| [IUC](design.md#qt-checkpoints) | [04](../../../requirements.md#req-ofcfg-04), [08](../../../requirements.md#req-ofcfg-08), [09](../../../requirements.md#req-ofcfg-09) | [M7](../../checklist.md#task-ofcfg-m7) | Rust group projection and QML inspection | Independent mixed loading, channel-wide pilot family, known/compl./data cells, read-only selection | [Group oracle](compliance.md#independent-conversion-checks-and-policy-decisions) · [Executed results](validation.md#executed-ofcfg-m7) | Complete |
| [Allocation](design.md#qt-checkpoints) | [05](../../../requirements.md#req-ofcfg-05), [08](../../../requirements.md#req-ofcfg-08), [09](../../../requirements.md#req-ofcfg-09) | [M8](../../checklist.md#task-ofcfg-m8) | Public resource_grid and Qt grid adapter | Independent grant/epoch/cell cross-check, bounded viewport and actual render | [Qt checkpoint](design.md#qt-checkpoints) · [Executed results](validation.md#executed-ofcfg-m8) | Complete |
| [Integration](design.md#ownership-and-integration-order) | [01](../../../requirements.md#req-ofcfg-01), [02](../../../requirements.md#req-ofcfg-02), [03](../../../requirements.md#req-ofcfg-03), [04](../../../requirements.md#req-ofcfg-04), [05](../../../requirements.md#req-ofcfg-05), [06](../../../requirements.md#req-ofcfg-06), [07](../../../requirements.md#req-ofcfg-07), [08](../../../requirements.md#req-ofcfg-08), [09](../../../requirements.md#req-ofcfg-09), [10](../../../requirements.md#req-ofcfg-10) | [M9](../../checklist.md#task-ofcfg-m9) | All affected public consumers, docs, skills, installed payloads | Full applicable regressions, independent scientific oracles, all compatible workflows and final visual review | [Release checks](compatibility.md#independent-acceptance-plan) · [Executed results](validation.md#executed-ofcfg-m9) | Complete |

## Runtime acceptance

| Milestone | Executed outcome | Implementation, tests and commits |
| --- | --- | --- |
| <a id="executed-ofcfg-m3"></a>OFCFG-M3 | Independent RF, profile, Table 31 and waveform controls passed at both spacings. CLI and installed native Python matched native outcomes. Schema-4 restores exact Basic bytes, generated base, Advanced edits and effective policies. Qt Load/Save/reopen, tampering and legacy regressions passed. | [M3 results and local revisions](implementation.md#basic-builder-and-projects). |
| <a id="executed-ofcfg-m4"></a>OFCFG-M4 | Tested 51 inputs, including 14 complete runs and 20 raw captures. Twenty maintained API programs ran through 28 invocations. All five upstream examples passed real Qt model Open, Save As, reopen, run and instrument checks. Native Rust/wheel reports agreed. Both staged payload inventories passed all 33 digests. | [M4 evidence](compatibility.md#basic-example-delivery-and-regression-checks) and local commit `a81b9fe1`. |
| <a id="executed-ofcfg-m5"></a>OFCFG-M5 | Real native Load, inspect, validate, transactional Apply, Cancel, Advanced and direction isolation passed. The lead inspected six native Linux PNGs on both carrier spacings, including invalid input, narrow layout and 150% scaling. | [Implementation and review](implementation.md#basic-and-advanced-workspace). |
| <a id="executed-ofcfg-m6"></a>OFCFG-M6 | The native application renders both FFT spacings, physical bounds, exclusions, unused bands and stable selected carriers during pan and zoom. A typed-only Qt component render verifies original indices with unavailable RF. All four 1600×900 captures were inspected. | [Implementation and review](implementation.md#ucd-frequency-plan). |
| <a id="executed-ofcfg-m7"></a>OFCFG-M7 | Real mixed, unscheduled and zero-loaded profile views matched public native group spans. Inspection remained passive. The scheduled grid returned the expected pilot role, original bin, frame symbol and coded bit. Four native PNGs were inspected. | [Implementation and review](implementation.md#iuc-modulation-groups). |
| <a id="executed-ofcfg-m8"></a>OFCFG-M8 | Three inspected native renders verified physical UCD context, grant identity, exact cell timing, coded capacity and independent repetition counts. Native model and QML lifecycle and resource-bound tests passed. | [Implementation and review](implementation.md#synthetic-map-grant-allocation). |
| <a id="executed-ofcfg-m9"></a>OFCFG-M9 | Final Rust, CLI, native Python, Qt and Ubuntu package checks passed. All 21 shipped saved projects opened with the extracted desktop. Independent 3.1 vectors, both spacings, legacy regressions and the optimized application renders were verified. | [Implementation and review](implementation.md#integrated-acceptance). |

The [graphical acceptance oracles](graphical-oracles.md) give fixture-specific physical spans, pilot roles and grant timing. The [operation evidence inventory](operation-test-results.json) maps native Rust and installed Python operations to their executed acceptance cases.

## Later gates

M2 froze the Basic input and persistence contracts. The
[continuous authorization](execution-authorization.md) covers M3–M9 and
delegates the graphical reviews to the integration lead. The lead inspected
renders at each graphical milestone and checked the final optimized application
and extracted package. See [integrated acceptance](implementation.md#integrated-acceptance)
and the [three-level validation strategy](../unified-qt-workbench/testing-strategy.md).
The [earlier numeric-form screenshots](../upstream-burst-profile-designer/validation.md#actual-rendered-baseline-and-inspection)
document the historical interface.

The locally verified scope is ordinary DOCSIS 3.1 scheduled data. DOCSIS 4.0
MAC-specific acceptance still requires the exact MULPI I09 source. Equipment
interoperability, hosted CI and native Windows installation have separate
evidence requirements.

## Whole-schedule grant map

[OFCFG-M8](../../checklist.md#task-ofcfg-m8) · [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08) · [Architecture](../../../architecture.md#simplified-upstream-ofdma-configuration). The [Qt instrument adapter](../../../../apps/qt/src/upstream/workbench/instruments/workspace.rs) reads the accepted policy through the public execution planner. The [whole-schedule view](../../../../apps/qt/qml/upstream/OfdmaGrantSchedule.qml) renders one row per advertised IUC.

The [adapter regressions](../../../../apps/qt/src/upstream/workbench/instrument_view/tests.rs) tested the distinction between Preview and Apply on ideal 50 kHz. Previewing 1 MiB left the accepted allocation at one grant. Applying it produced 4,246 grants and 8,492 frames. Inspecting IUC 13 preserved the generation and the counts. Applying a new scheduled IUC on a Basic recipe moved its planned grants to the selected profile.

On Ubuntu, all 185 upstream Qt Rust tests and 521 QML checks passed. The final focused grid and workspace suites passed 34 and 11 checks, including mouse activation of IUC 13 and on-demand grid loading. Formatting, all-target Qt Clippy, the final facade boundary and the documentation traceability checks passed. This change only consumes existing public operations. Wheel, scientific-engine and packaging suites were outside this presentation change.

The rebuilt native Qt executable reopened these accepted workbench settings:

| Source and view | Observed |
| --- | --- |
| Ideal 50 kHz, 1 MiB, dark | The [1600 × 900 overview](../../../images/workbench/upstream-grant-schedule-dark.png) showed the 8,388,608-bit target, 4,246 scheduled IUC 5 grants and 8,492 frames. The separate IUC 13 row showed zero grants. |
| Ideal 50 kHz, light, Inspect profile on IUC 13 | The profile page reported viewing IUC 13 with QPSK and pilot pattern 1. IUC 5 stayed scheduled, and the configured generation stayed the same. |
| Ideal 25 kHz, 1,000,000 bits, light | The map showed 238 IUC 5 grants and 476 frames, with zero for IUC 13. Both profile actions were visible. |
| Ideal 25 kHz, original allocation, light | The base-grant drill-in showed one planned grant. At frame 1, symbol 3, carrier 256, the complementary cell carried one coded bit. The full frame held 2,558 coded bits and the base grant 5,116. |

The VM desktop captures were 1210 × 736. The wide capture used Qt’s offscreen software renderer. Both themes showed both IUC rows and readable grant counts. The narrow cell view scrolls for details below the chart. Local PNGs and logs are under `docs/development/local/ui-review/grant-schedule/`.
