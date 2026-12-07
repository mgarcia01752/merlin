# Engineering guidance validation

Scope: [DEV-GUIDE-01 design and requirements](design.md), MERLIN branch
[integration branch](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/engineering-guidance/validation.md#L4), baseline `096d5a476194d4f2e016863d723b225257bb6037`.
Source: the [fingerprinted foundation working-tree candidate](source-inventory.json),
reviewed 2026-11-20. This record covers documentation and discovery only.

## Checks

Passed on 2026-11-20:

| Check | Observed result |
| --- | --- |
| `git diff --check`, plus whitespace/final-newline checks on new Markdown | Passed. |
| One-off Python comparison of each tracked candidate against HEAD using line sequence comparison | All original lines in all 9 edited files preserved; no deletions or replacements. |
| Original checklist ID/status comparison against HEAD | All 274 existing identified task statuses preserved. DEV-GUIDE-01 is the only added task. |
| One-off added-link validation, checking destination files and Markdown heading fragments | All 72 added local file/fragment links resolved across 15 affected Markdown files. Existing unrelated links were outside this check. |
| Relative discovery-link checks against canonical skill folders | All 24 links resolved correctly, including the 4 new links. |
| Skill creator `scripts/quick_validate.py` against each canonical `skills/*` folder | All 12 skills passed metadata validation. This is structural validation, not runtime behavior evidence. |
| Source inventory SHA-256 and Git state comparison | All 29 selected foundation file hashes, source HEAD and status fingerprint matched the reviewed candidate. |
| Candidate scope and Git-state checks | Documentation/skill Markdown, source-identity JSON and relative discovery links only; index empty, baseline HEAD/master unchanged, active branch correct. |

The one-off checks ran with `python3` from the MERLIN root, using read-only Git,
filesystem, link and hash inspection. No validator, installer or test suite from
foundation was executed. No new executable tooling was added to MERLIN.

## Semantic review

- GUIDE-R1: checked additions against original instructions and retained existing
  package targets, direct-update behavior, Git helpers and all domain/API boundaries.
- GUIDE-R2: followed GUIDE-R2 → DEV-GUIDE-01 → the architecture/file plan → these
  checks, including the reverse link. The dependency chain is the four ordered
  design steps; no runtime implementation prerequisite is hidden. Planning and
  deferred scope remain distinct from accepted runtime support.
- GUIDE-R3: reviewed the staged-code/unstaged-docs/untracked-helper example against
  the external-review procedure; each state receives content review with no index
  reset or inferred authorship. The evidence reference preserves unknown/offline
  source status and distinguishes local, native and hosted claims.
- GUIDE-R4: checked the new skills' local resource links and canonical catalog;
  no required foundation helper/template path or absolute discovery link was introduced.
- GUIDE-R5: retained the dirty-candidate label and explicit lack of remote freshness
  verification; selected contents/state were rechecked before handoff.

These are documentation/semantic reviews, not executions of the illustrative
cancellation, parser, package, UI or installer scenarios described by the skills.
The official checklist may mark this guidance task complete; all unrelated runtime
tasks retain their prior status.

## Evidence limits

No Rust or Qt implementation, dependency, schema, helper, package or workflow
changed. Simulation tests, Qt builds, installation, native platform behavior,
hosted CI and hardware interoperability were not exercised by this task.
The foundation checkout was read locally; latest remote/publication status was not
checked. No commit, push or merge is part of this adoption.

## December 1 checklist reconciliation

The [current audit](../../checklist-review.md#current-checklist-reconciliation) compares the 381 parent tasks and 60 substeps on master at `8b23dca6` with their recorded implementation and acceptance. It routes the six newly checked historical parents to release `31a67e63`, traces both newly checked substeps and gives a disposition for each remaining open owner. [Architecture](../../../architecture.md#requirements-and-historical-evidence-ownership) · [REQ-COM-TRACE-01](../../../requirements.md#req-com-trace-01) · [DEV-GUIDE-01](../../checklist.md#task-dev-guide-01).

The [existing feature-documentation entry point](../../../../tools/validation/feature_documentation.py) now also calls the [canonical checklist check](../../../../tools/validation/checklist_traceability.py). Its [independent test fixtures](../../../../tools/validation/test_checklist_traceability.py) exercise open and checked routes, missing and external links, duplicate IDs, nested tasks and historical dispositions. It checks recorded relationships. The lead still has to inspect what the tests demonstrated and whether that covers the acceptance criteria.

| Executed in the isolated reconciliation checkout | Outcome |
| --- | --- |
| `python3 tools/validation/integration_traceability.py --root .` | Passed task, requirement, architecture and recorded implementation-chain checks. |
| `python3 tools/validation/feature_documentation.py --root .` | Passed the existing Markdown and functional-document checks and the extended checklist scan. The extended scanner covered 585 requirement definitions, 381 top-level tasks and 60 substeps. All 127 historical downstream routes resolved. |
| `python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'` | Passed. The extended governance checker alone passed 18 positive and negative fixtures, including deliberate broken links and false completeness claims. |
| Development-workflow skill metadata validation and `git diff --check` | Both passed. |

The audit reuses the recorded release and scientific evidence at their original revisions. It performed no new hosted release, installation, UI interaction or PHY simulation for the historical status changes.
