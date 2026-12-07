# Source documentation and evidence review

MERLIN baseline: `fa26de619b5d28a442c42e46ad1ed19262a9d08a`; source baseline: `69b38071cd3ebebc4eb96849f82b7871ab8da5ec`.
Reviewed 2026-11-20. Source checkout remains read-only. All 46 tracked source
Markdown documents and all 30 upstream feature design/validation/coverage records
are inventoried below, alongside 103 source checklist IDs and 59 requirement
mappings in the [machine-readable inventory](source-inventory.json).
The inventory also fingerprints 148 existing MERLIN architecture/requirements/
checklist/feature records and 52 source test/vector/fixture files.

## Interpretation and preservation

**Merge** carries behavior/decisions into an existing canonical MERLIN owner.
**Adapt** changes ownership, identifiers, paths or scope for the unified design.
**Retain** preserves a selected historical technical reference locally, clearly
labeled source-only. **Exclude** rejects redundant/obsolete repository-specific
instructions from active MERLIN guidance; it does not delete the original.

Original source documentation, vectors and captures are not deleted or modified.
All original source documents have exact commit URLs and SHA-256 fingerprints.
The complete 23 detailed stage definitions plus PRBS/Pre-Eq/RxMER are retained in
[scientific stage contracts](references/upstream-stage-contracts.md), keeping their
equations, state, budgets, source tables and limitations. The canonical architecture
selects local owners and explicit adaptations; this historical appendix supplies
technical detail and is not another current architecture or acceptance checklist.

The 11 selected retained records preserve independent LDPC audit outcomes,
validation chronology, the complete 108-row configuration coverage matrix and
four deferred extension designs. Links in retained source text point to pinned
source records; absent private/generated targets are plain provenance paths,
not broken local links or a promise that a fresh clone contains them.
Source product identifiers, commands and artifact names appear only as historical
technical/legal provenance in these development references. No user guide or
runtime product identity is renamed or populated with obsolete branding.

## Per-document decisions

| Source document at exact revision | Decision | MERLIN destination / reason |
| --- | --- | --- |
| [Original citation: docs/architecture.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L40) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/README.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L41) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/build.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L42) | **Exclude** | [Local owner](../../../../skills/development-workflow/SKILL.md) — Redundant source repository workflow/paths/status; retain MERLIN-specific foundation, setup, Git, cache and delivery policy. Original remains pinned and is not deleted. |
| [Original citation: docs/development/checklist.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L43) | **Adapt** | [Local owner](../../checklist.md#unified-backend-integration) — Every source task maps to a local gate/deferred decision; source checkmarks do not transfer. |
| [Original citation: docs/development/features/backend-delivery/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L44) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/backend-stages/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L45) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/backend-stages/validation.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L46) | **Retain** | [Local owner](references/backend-stages-validation.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/capture-formats/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L47) | **Adapt** | [Local owner](../../../architecture.md#unified-pnm-and-capture-admission) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/capture-formats/validation.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L48) | **Retain** | [Local owner](references/capture-formats-validation.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/channel-simulator/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L49) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/cm-us-tx/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L50) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/cmts-us-rx/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L51) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/code-layout/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L52) | **Exclude** | [Local owner](../../../../skills/development-workflow/SKILL.md) — Redundant source repository workflow/paths/status; retain MERLIN-specific foundation, setup, Git, cache and delivery policy. Original remains pinned and is not deleted. |
| [Original citation: docs/development/features/development-setup/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L53) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/extension-designs/channel.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L54) | **Retain** | [Local owner](references/extension-designs-channel.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/extension-designs/ranging.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L55) | **Retain** | [Local owner](references/extension-designs-ranging.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/extension-designs/receiver.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L56) | **Retain** | [Local owner](references/extension-designs-receiver.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/extension-designs/ui.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L57) | **Retain** | [Local owner](references/extension-designs-ui.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/foundation/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L58) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/foundation/validation.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L59) | **Retain** | [Local owner](references/foundation-validation.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/ldpc-source-audit/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L60) | **Merge** | [Local owner](../../../architecture.md#unified-shared-dsp-and-fec) — Preserve independent audit/parity/shortening decisions and existing full validation reference; acceptance must be rerun in fec-codec. |
| [Original citation: docs/development/features/ldpc-source-audit/validation.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L61) | **Retain** | [Local owner](references/ldpc-source-audit-validation.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/prbs-source/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L62) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/public-api/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L63) | **Adapt** | [Local owner](../../../architecture.md#unified-rust-python-and-cli-apis) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/remaining-delivery/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L64) | **Adapt** | [Local owner](../../../architecture.md#unified-rust-python-and-cli-apis) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/remaining-delivery/validation.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L65) | **Retain** | [Local owner](references/remaining-delivery-validation.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/requirements/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L66) | **Exclude** | [Local owner](../../../../skills/development-workflow/SKILL.md) — Redundant source repository workflow/paths/status; retain MERLIN-specific foundation, setup, Git, cache and delivery policy. Original remains pinned and is not deleted. |
| [Original citation: docs/development/features/rxmer-capture/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L67) | **Adapt** | [Local owner](../../../architecture.md#unified-pnm-and-capture-admission) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/rxmer-capture/validation.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L68) | **Retain** | [Local owner](references/rxmer-capture-validation.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/software-development-checklist/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L69) | **Exclude** | [Local owner](../../../../skills/development-workflow/SKILL.md) — Redundant source repository workflow/paths/status; retain MERLIN-specific foundation, setup, Git, cache and delivery policy. Original remains pinned and is not deleted. |
| [Original citation: docs/development/features/upstream-inputs/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L70) | **Adapt** | [Local owner](../../../architecture.md#unified-pnm-and-capture-admission) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/upstream-signal-path/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L71) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/features/us-configuration-json/coverage.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L72) | **Retain** | [Local owner](references/us-configuration-json-coverage.md) — Preserve full historical source evidence, field coverage or deferred design, explicitly without MERLIN runtime acceptance. |
| [Original citation: docs/development/features/us-configuration-json/design.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L73) | **Adapt** | [Local owner](../../../architecture.md#unified-pnm-and-capture-admission) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/development/foundation-adoption.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L74) | **Exclude** | [Local owner](../../../../skills/development-workflow/SKILL.md) — Redundant source repository workflow/paths/status; retain MERLIN-specific foundation, setup, Git, cache and delivery policy. Original remains pinned and is not deleted. |
| [Original citation: docs/development/setup.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L75) | **Exclude** | [Local owner](../../../../skills/development-workflow/SKILL.md) — Redundant source repository workflow/paths/status; retain MERLIN-specific foundation, setup, Git, cache and delivery policy. Original remains pinned and is not deleted. |
| [Original citation: docs/git.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L76) | **Exclude** | [Local owner](../../../../skills/development-workflow/SKILL.md) — Redundant source repository workflow/paths/status; retain MERLIN-specific foundation, setup, Git, cache and delivery policy. Original remains pinned and is not deleted. |
| [Original citation: docs/reference/distribution.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L77) | **Adapt** | [Local owner](../../../architecture.md#unified-backend-integration) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/reference/specifications.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L78) | **Merge** | [Local owner](source-review.md#normative-provenance) — Preserve edition/hash/page claims with evidence level; no private corpus or unperformed PDF verification. |
| [Original citation: docs/requirements.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L79) | **Merge** | [Local owner](../../../requirements.md) — All 59 behavior/acceptance contracts mapped uniquely; source aliases preserved; explicit local policy adaptations recorded. |
| [Original citation: docs/sw-facts/README.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L80) | **Exclude** | [Local owner](../../../../skills/development-workflow/SKILL.md) — Redundant source repository workflow/paths/status; retain MERLIN-specific foundation, setup, Git, cache and delivery policy. Original remains pinned and is not deleted. |
| [Original citation: docs/user/README.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L81) | **Adapt** | [Local owner](../../../architecture.md#unified-rust-python-and-cli-apis) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/user/capture-inspection.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L82) | **Adapt** | [Local owner](../../../architecture.md#unified-pnm-and-capture-admission) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/user/measured-experiments.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L83) | **Adapt** | [Local owner](../../../architecture.md#unified-pnm-and-capture-admission) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/user/rxmer-captures.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L84) | **Adapt** | [Local owner](../../../architecture.md#unified-pnm-and-capture-admission) — Adapt technical ownership and scope into canonical MERLIN integration records. |
| [Original citation: docs/user/upstream-experiments.md](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/unified-backend/source-review.md#L85) | **Adapt** | [Local owner](../../../architecture.md#unified-rust-python-and-cli-apis) — Adapt technical ownership and scope into canonical MERLIN integration records. |

## Normative provenance

These are **preserved source-review claims**, not new PDF inspections in this task.
Private PDFs/extractions/page images remain unshipped. The controlling edition and
endpoint must be checked before algorithm/format implementation; a hash identifies
an input, not independently verified scientific correctness.

| Authority | Preserved source scope | Original PDF SHA-256 |
| --- | --- | --- |
| CM-SP-PHYv3.1-I20-230419 | §7.4 and §9.4.8; Table8 p52, matrices/right shifts pp56–57, shortening p58; transform/prefix/window; Pre-Eq §7.4.17 pp106–108. | `304c26937f5beaf7ffddc88158abacead4ead2bc29e6acaae5226898c9f716bc` |
| CM-SP-PHYv4.0-I07-250627 | §7.2.4/§7.3.4 upstream delegation; original source reports extraction review, not a blanket rendered-PDF check. | Retain edition metadata; do not invent a missing original-PDF hash. |
| CM-SP-MULPIv3.1-I25-230419 | UCD Type51/version5 envelope and multipart, Tables28/29, represented MAP/P-MAP/IUC and 108-field coverage. | `fe9daf3d2bcee2a84b34cfcfed1094841efb04baa6136d1fe44d776a9a8afc1a` |
| CM-SP-CCAP-OSSIv3.1-I18-200610 | Upstream CCAP RxMER, §7.3.2.5, Tables397/410; source pp396/397/419 and context418–420/608. | `a74611960b377d8f23e9d9929af6c272c671164eba858a087432e7ce66c0d0aa` |
| CM-SP-CM-OSSIv3.1-I27-250219 | AnnexD.2.13 Tables77/78 pp187–192; applied-bank s2.13 versus last-update s1.14, with external operation/base/probe/status context. | `29f0ebf32c4c38610b1b9c10a418ffff4045c34def0ffbe4e85fc674cb5b91de` |

## Independent numerical evidence

Retain the [full LDPC audit](references/ldpc-source-audit-validation.md).
It records all490 independently transcribed matrix cells, 15 base-row and three
lifted-edge fingerprints, 20 frozen impulse parity supports, long/medium
transcription corrections and unchanged short definitions. Fingerprints detect
preservation/transcription drift; they are neither cryptographic proofs nor
external interoperability vectors. The Gaussian arithmetic oracle shares production
matrix data and cannot replace the independent page-derived fixtures.

The [inventory](source-inventory.json) retains exact source links/hashes for
`crates/ldpc/src/tests/{source_audit,source_fixtures,oracle}.rs`, the independent
Rust source-reference generator and the stage/API/native test and measurement
fixtures. Their originals stay in the untouched pinned source until validated
local replacements exist. No expected values may be regenerated from production
constants to conceal changes; record the cause, independent oracle and numerical
difference before accepting a deliberate fixture correction.

## Status chronology and exclusions

Source architecture/feature records mix historical design-time unchecked lists
with later synthetic, format-inspection and measured-delivery results. Preserve
that chronology rather than flattening it into one accepted-support claim. The
[remaining-delivery evidence](references/remaining-delivery-validation.md) is the
later source report; its 109 Rust/17 native tests, local packages and setup guests
remain source evidence only. They have not run in unified MERLIN.

Ordinary scheduled-data source support is not blind acquisition, live ranging,
full MAC/scheduling, external device interoperability or arbitrary vendor PNM
compatibility. Original Tx/Rx chain budgets, normalized noise assumptions,
explicit flag profiles, coverage limitations and external association requirements
remain in the retained contracts/coverage/evidence. Source schema/product labels
must be explicitly adapted without relabeling original bytes or confusing schemas.

The source rule to clean Cargo outputs is excluded: MERLIN preserves stable build
artifacts/caches. Its prohibition on depending on a MERLIN checkout becomes a
prohibition on external checkout/runtime dependencies, not a prohibition on
MERLIN's own local crates. Source setup/CI/package targets and completed design
extensions do not replace MERLIN delivery policy. Shared API conventions are
adopted without retaining a separate source facade, Python package or CLI.

## Completion boundary

INT-DOC-01 can accept this design/traceability consolidation after static checks.
INT-DOC-02 stays open until all ten user criteria hold against actual integrated
paths, API/PNM behavior, current user documentation and passing MERLIN evidence.
Do not delete original technical references merely because they are inventoried,
replaced by a summary, or passed tests in their source workspace.

## Functional ownership after DOC-ORG-01

The approved zero-move mapping adds active MERLIN feature owners below. This
integration area retains migration decisions, source identities and historical
acceptance. All 12 references and all original 170 paths remain available;
none of their source-only pass states transfers to local runtime acceptance.
The [frozen proposal/inventory](feature-documentation-inventory.json) records the
original decision; [current routing](source-inventory.json) and
[structural evidence](validation.md#doc-org-01-functional-documentation-acceptance)
record execution. The canonical
[architecture](../../../architecture.md#requirements-and-historical-evidence-ownership),
[requirements](../../../requirements.md#req-com-doc-01) and
[DOC-ORG-01](../../checklist.md#doc-org-01) govern this documentation change.

| Functional owner | Active feature record | Delivery gates |
| --- | --- | --- |
| FEC | [fec/design.md](../fec/design.md) | [INT-FEC-01](../../checklist.md#int-fec-01), [INT-DSP-01](../../checklist.md#int-dsp-01) |
| DSP | [signal-processing/design.md](../signal-processing/design.md) | [INT-REUSE-01](../../checklist.md#int-reuse-01), [INT-DSP-01](../../checklist.md#int-dsp-01) |
| OFDMA configuration / grants / source | [ofdma/configuration.md](../ofdma/configuration.md) | [INT-US-CONFIG-01](../../checklist.md#int-us-config-01) |
| OFDMA transmitter | [ofdma/transmitter.md](../ofdma/transmitter.md) | [INT-US-TX-01](../../checklist.md#int-us-tx-01), [INT-FEC-01](../../checklist.md#int-fec-01) |
| OFDMA receiver | [ofdma/receiver.md](../ofdma/receiver.md) | [INT-US-RX-01](../../checklist.md#int-us-rx-01), [INT-FEC-01](../../checklist.md#int-fec-01), [INT-DEFER-01](../../checklist.md#int-defer-01) |
| OFDMA channel / reference planes | [ofdma/channel.md](../ofdma/channel.md) | [INT-US-CH-01](../../checklist.md#int-us-ch-01), [INT-PNM-02](../../checklist.md#int-pnm-02), [INT-DEFER-01](../../checklist.md#int-defer-01) |
| OFDMA Pre-Eq | [ofdma/pre-equalization.md](../ofdma/pre-equalization.md) | [INT-US-TX-01](../../checklist.md#int-us-tx-01), [INT-PNM-01](../../checklist.md#int-pnm-01), [INT-PNM-02](../../checklist.md#int-pnm-02) |
| PNM upstream inputs | [pnm-measurement-inputs/upstream.md](../pnm-measurement-inputs/upstream.md) | [INT-PNM-01](../../checklist.md#int-pnm-01), [INT-PNM-02](../../checklist.md#int-pnm-02) |
| Public Rust / Python API | [high-level-api/upstream.md](../high-level-api/upstream.md) | [INT-US-LOOP-01](../../checklist.md#int-us-loop-01), [INT-RUST-01](../../checklist.md#int-rust-01), [INT-PY-01](../../checklist.md#int-py-01), [INT-CLI-01](../../checklist.md#int-cli-01) |

Existing downstream design folders retain ownership and stable links. The new
records provide current local interface/status interpretation and link complete
source equations/evidence instead of duplicating historical documents. Deferred
ranging, wider channel/receiver and upstream Qt designs remain explicitly deferred.
The current sparse LDPC leaf has its own MERLIN evidence; the archived appendix's
older all-pending wrapper remains a preserved historical statement.
