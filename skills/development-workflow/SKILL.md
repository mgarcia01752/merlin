---
name: development-workflow
description: Plan MERLIN changes through architecture, requirements and dependency-ordered tasks. Use for feature planning, changes to existing owners, or implementing queued development prompts.
---

# MERLIN development workflow

Start from the user's goal and constraints, the active branch/worktree, and the
current [architecture](../../docs/architecture.md),
[requirements baseline](../../docs/requirements.md),
[official checklist](../../docs/development/checklist.md), [development status](../../docs/development/status.md) and relevant feature
records. A new feature in MERLIN follows the **existing-codebase** path: inspect
current owners before choosing a design. A genuinely new standalone component
still needs an explicit boundary and dependency justification.

Planning produces reviewable design, requirements and tasks. It does not authorize
source migration, installation, commits or publication. Continue only within the
user's requested scope. Preserve prior accepted constraints when the task evolves.

## Local AI prompt queue

| Directory | Role |
| --- | --- |
| `docs/development/ai-prompts/` | Inbox. Place original prompt files here. |
| `docs/development/local/ai-prompts/` | Active processing directory. Work from the copies here. |

Git ignores both directories. When starting or resuming authorized queue work,
check both directories directly. Create the active directory if needed and
copy each in-scope inbox file into it under the same filename. Leave the
original in place. Resume an existing working copy without overwriting it or
counting its inbox original as a second task. A request to process the queue
covers all pending prompts. A request scoped to one task covers only matching
prompts. Planning-only and skill-only requests leave both directories untouched.

In the active directory, read the leading decimal digits of each filename as its sequence number.
Process numbered files in ascending numeric order, including `0000` as zero.
Process files without a leading number last. Use filename order to break ties
and to order the unnumbered files.

For each prompt, check the existing checklist and validation evidence before
implementing outstanding work through the normal ARC workflow. Keep the
prompt files local and record implementation evidence in the owning task.

## Architecture before implementation

Use **Architecture → Requirements → Checklist → Implementation → Tests →
Evidence → Acceptance**. Reconcile the three canonical records before acceptance. Maintain a proportional
`docs/development/features/<feature>/design.md`, following
[coding-style](../coding-style/SKILL.md#per-task-design-records).
Small changes may reuse existing requirements, official tasks and supporting design records.

Name owners, inputs/outputs, units, missing/unsupported values, lifecycle,
failure/cancellation behavior, resource bounds and consumers where applicable.
For each affected stage, list concrete repository-relative implementation,
test and build/registration files with Add (planned), Edit or Reuse dispositions.
Verify existing paths; format proposed paths as code rather than broken links.
An unresolved placement is an open decision, not implemented support.

Link overview stage names to their canonical sections. Give diagrams a linked
companion index when their labels cannot navigate reliably. Keep IDs and anchors
stable and describe placeholders explicitly. When materially revising an older
stage, clarify its owner/file map without duplicating its design or rewriting
unrelated historical records.

### Milestone handoff and acceptance

Before dispatch, give each specialist the architecture section, requirement IDs,
checklist IDs, dependencies, exact file boundaries and acceptance criteria.
The integration lead alone edits and reconciles canonical ARC and records acceptance. For a fix, reuse its
existing requirement and add the missing regression to that task. Record commands
and actual outcomes, including unexecuted gates, the applicable specification
edition/clauses and inspected native Qt images where relevant. Link architecture,
requirements, checklist, source, tests and evidence in both directions. Check
affected examples and compatibility. Run the [repository audit](../../docs/development/checklist-review.md#repeatable-audit).
The handoff identifies these links, changed files, limitations, traceability
result and next eligible task. A worktree pass remains scoped to that revision.

## ARC change rules

Use the three original records linked above for every functional addition, modification and removal. Feature designs, the existing detailed Qt checklist, test fixtures and validation receipts support the canonical decisions. Preserve original record identities and their historical meaning.

| Change | Lead action before implementation |
| --- | --- |
| Addition | Extend the owning architecture section, add the testable requirement and official delivery task where needed, and connect them in both directions. Name the source owner, prerequisites, tests and acceptance criteria. |
| Compatible modification | Keep the IDs. Update the affected contract and task criteria, append a dated `Revision:` with the rationale, and retain earlier acceptance and evidence alongside the new result. |
| Incompatible modification | Create successor IDs and link the original records to their replacements. Preserve the former contract, completion and validation scope. Route active dependencies to the successor. |
| Removal or deferral | At the original record add `Lifecycle: Deprecated`, `Superseded`, `Removed from active implementation` or `Deferred`. Include `Reason:` and `Change:` with the decision/issue/revision. Use `Successor:` with a local link to the replacement in the same canonical document, or `Disposition:` with the outcome or reactivation condition. Superseded requires a successor. Separate inline fields with semicolons or table cells. Preserve the past evidence and checkbox. |

For new or materially revised official tasks, use `Dependencies:` (stable task links/IDs or `none`), `Implementation:`, `Tests:`, `Acceptance:` and `Evidence:` fields. Link the actual owner and test file. Open tasks can use an explicitly planned path in backticks. Identify exact cases in the linked record. The corresponding architecture section links back to the requirement. The requirement and official task link to each other. Record any requirement prerequisites in a `Dependencies:` field. Use `Historical:` or `Historical references:` for citations to retired records.

At acceptance, link `Evidence:` to a scoped validation heading with a return link to the official task and a line beginning with literal `Executed:`, followed by the actual command in backticks, an em dash, `exit 0`, an em dash and the observed passing result. A JSON receipt can instead carry the official task ID in `task`, the executed `command`, integer `exit_code` and `outcome`. Include the tested revision in the result when repeating an identical run. Append fresh evidence for revised acceptance and retain earlier commands, outcomes, failed attempts and known gaps. The lead verifies the command, tested revision and scientific scope before checking the task.

Run the [repository audit](../../docs/development/checklist-review.md#repeatable-audit), including `--arc-base` for the whole functional change from its pre-planning Git revision. The normal gate follows integrated Git history to protect stable records and completed states while allowing additive text. Do not create another architecture, requirement register or feature checklist. Every specialist reports the affected architecture sections, requirement/task IDs, modified files, executed tests, evidence and any retired records to the lead. Coordinate a single canonical writer.

## Reuse decisions

Trace entrypoint → adapter → owner → dependency, plus error/result propagation.
Inspect callers, tests, registration, units, normalization, bit/sample ordering,
state, concurrency, persistence and public consumers. Matching names or numeric
dimensions alone do not prove equivalent behavior.

Record each substantive candidate using this table in the feature design:

| Path and symbol | Current contract and evidence | Requirement gap | Decision / destination |
| --- | --- | --- | --- |
| Exact inspected source path and operation | Semantics, tests and limits | Required behavior still missing | REUSE, SHARE, ADAPT, SEPARATE or DEFER; exact owner path |

**REUSE** uses an existing owner directly; **SHARE** consolidates proven equivalent
operations; **ADAPT** shares a kernel while preserving direction/format contracts;
**SEPARATE** retains incompatible semantics; **DEFER** leaves an unproven or
unjustified consolidation pending, with its reason and next evidence needed.
Keep normative direction-specific tables/state machines distinct unless evidence
supports sharing. Extract for real consumers, not directory symmetry. Missing
in-tree callers do not establish that a public interface is unused.

Preserve imports through re-exports when required. Record migration impact and
independent numerical/behavior checks before replacing working implementations.
Actual material imports also follow the
[reused-material audit](../coding-style/SKILL.md#reused-material-audit).

## Linked requirements and tasks

For new or materially revised scope:

1. Assign stable requirement IDs with observable MUST/MUST NOT or SHALL/SHALL NOT
   acceptance and direct architecture-section links. Keep project acceptance
   separate from specification normative force and optional modem capabilities.
2. Give each active task a stable component ID, direct requirement links,
   explicit prerequisite IDs, acceptance evidence and applicable architecture/file
   owner links. If there is no design impact, say why. Order dependencies before
   consumers and reject unknown IDs or dependency cycles.
3. Requirements identify their delivery tasks in return. Every in-scope requirement
   has a task or an explicit deferred/excluded decision and future acceptance gate.
   Include cancellation, limits, compatibility and documentation where affected.
4. Preserve existing IDs and completion history. The
   [official checklist](../../docs/development/checklist.md) owns overall status;
   the [UI checklist](../../docs/development/ui-checklist.md) supplies subordinate Qt
   detail. Keep new delivery tasks in the official checklist. Keep parent milestones open until all
   mandatory parts pass. When a past acceptance is invalidated, retain the old
   result and open a linked corrective task with the reason and new criteria.

For example, a cancellation change first names the accepted-result owner and
candidate/commit boundary in architecture. Requirement `CANCEL-R1` then requires
preserving accepted results after failure/cancellation. A task such as
`JOB-CANCEL-01` links that requirement and owner, names its actual prerequisites,
and accepts only when late-completion and partial-result cases pass through the
affected public consumers. Replace these illustrative IDs/links with actual
records; a diagram or compilation alone cannot satisfy that acceptance.

## Validate and reconcile

Every change to user-visible behavior, a public contract or persisted settings requires a companion edit to the owning user or API guide in the same change.
A Workbench JSON change requires a companion edit to the user-facing file
reference in the same change. Follow the [saved-workbench contract](../public-api/SKILL.md#saved-workbench-compatibility)
and link the verified example or compatibility test before closing the checklist item.

### Choose local tests by change scope

For a focused change, inspect the whole diff and its consumers. Combine the
applicable checks when a change spans more than one row.

| Changed behavior | Local validation |
| --- | --- |
| Documentation, skill prose or documentation images only | Skip application builds and runtime suites. Check the links, commands, skill metadata, images or traceability that changed. |
| Qt presentation only, including QML and UI-only Rust adapter code | Run the affected Qt/QML tests. Build the desktop and exercise the changed interaction or layout. Skip unrelated backend suites and Python wheel builds. |
| Rust backend behavior | Start with the affected crate and feature tests. Run the full Rust workspace suite for shared DSP/FEC, API or execution changes that span crates. Exercise affected Qt, CLI and native Python consumers. |
| Build tools, CI, installers, schemas or fixtures | Exercise the changed tool or contract and the consumers that use it. A Windows picker check needs native Windows evidence. A changed numerical vector needs its scientific regression even if the diff contains no Rust source. |

Record the checks run and the reason for each omitted suite. Checklist acceptance,
integration milestones, releases and hosted CI keep their existing gates.

Apply [scientific-testing](../scientific-testing/SKILL.md) for signal processing
and input contracts, [public-api](../public-api/SKILL.md) for APIs/persistence and
[ui-design](../ui-design/SKILL.md) for Qt work. Preserve AGENTS' scoped build/test
commands, stable build profiles and caches.
For unified Qt integration, select Level 1 focused checks, Level 2 official-task
acceptance or Level 3 milestone/final checks using the
[risk-based strategy](../../docs/development/features/unified-qt-workbench/testing-strategy.md).
Apply its mandatory consumer expansion and record actual execution, not-required
checks/reasons and deferred gates. Focused subunit evidence cannot complete a
parent task without its complete relevant acceptance checks.

Check one complete requirement → task → owner/test chain, cross-cutting and deferred
scope, duplicate IDs, missing dependencies and fragment targets. Preserve old
assertions/parameter coverage when moving tests. Record actual checks and limits,
then reconcile architecture, requirements, checklist and user guides. Partial or
unverified runtime acceptance stays open.

Read [evidence and selective adoption](references/evidence.md) when recording
facts, relying on changeable guidance, reviewing setup or updating shared practices.
Use [external-change-review](../external-change-review/SKILL.md) when the candidate
includes unfamiliar work from another session, developer or tool.

## Support policy adoption

Use the [current platform policy](../../tools/development/platform-support.json) for new work. Record target changes and actual acceptance separately in the [lifecycle record](../../docs/development/features/platform-lifecycle/design.md).

For a Rust update, compare the official stable distribution with the exact
checkout pin. Check all project-owned Cargo compiler floors, native overrides
and user setup commands. Keep imported code's declared compiler floor when
linting that code in a MERLIN build script. Record scientific results and
installed native consumer evidence against the same candidate.
