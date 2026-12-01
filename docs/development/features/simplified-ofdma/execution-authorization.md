# MERLIN — Continuous OFCFG Implementation Authorization

## 1. Authorization

I approve the M2 Basic OFDMA v1 contract and authorize continuous implementation of all remaining OFCFG milestones on MERLIN `master`, beginning with OFCFG-M3 and continuing through the final milestone defined in the development plan.

This instruction supersedes all previous instructions requiring you to stop after an individual milestone or wait for approval before proceeding to the next milestone.

**Do not stop after M3. Continue until all remaining OFCFG milestones and their associated tasks are implemented, validated, documented and committed.**

## 2. Implementation Baseline

Use the following as the authoritative starting point:

- `docs/development/features/simplified-ofdma/m2-contract.md`
- `docs/development/features/simplified-ofdma/m2-field-ledger.md`
- Existing architecture documents.
- Existing requirements documents.
- Existing development plans and checklists.
- Applicable CableLabs DOCSIS specifications.

Review the entire OFCFG development plan before proceeding. Identify all remaining milestones, dependencies, acceptance criteria and outstanding tasks.

## 3. OFCFG-M3 Implementation

Complete the previously authorized M3 scope:

- Implement the ordinary DOCSIS 3.1 Basic-to-canonical builder in Rust.
- Expose the implementation through `merlin::upstream`, native Python and CLI.
- Reuse the existing upstream scientific engine.
- Implement the schema-4 Save/Open contract for upstream Basic projects.
- Preserve exact Basic input, template identity, generated canonical configuration, subsequent Advanced edits and effective session settings.
- Preserve downstream, canonical upstream, measured-plan and legacy saved-project behavior.

Validate:

- Independent M2 vectors for both 25 kHz and 50 kHz.
- Mixed-IUC allocation.
- Table 31 encoding.
- Invalid input handling.
- Atomic rejection.
- Waveform recovery.
- Rust/Python/CLI parity.
- Save/Open through the existing Qt project path.

## 4. Continuous Milestone Execution

After completing M3, automatically proceed to M4 and every subsequent milestone defined in the approved OFCFG development plan.

For each milestone:

1. Review the applicable architecture, requirements and specifications.
2. Identify implementation dependencies.
3. Implement all associated tasks.
4. Execute unit, integration, regression and acceptance tests.
5. Resolve implementation defects and test failures.
6. Update documentation and traceability.
7. Record acceptance evidence.
8. Create focused local Git commits.
9. Mark the milestone complete only when its acceptance criteria are satisfied.
10. Immediately proceed to the next milestone without requesting additional authorization.

Do not treat the completion of a milestone, successful build, passing test suite or Git commit as a stopping point.

## 5. Architecture and Requirements Traceability

Maintain bidirectional traceability throughout implementation:

**Architecture → Requirements → Development Checklist → Implementation → Tests → Acceptance Evidence → Git Commit**

Ensure that:

- Every implementation task maps to an existing requirement.
- Every requirement maps to the applicable architecture.
- Every completed checklist item references verifiable evidence.
- Newly discovered requirements are documented before implementation.
- No requirement is marked complete solely because code exists.
- No milestone is marked complete while mandatory acceptance criteria remain unsatisfied.
- Existing documentation and traceability validation tools continue to pass.

## 6. DOCSIS Specification Compliance

Validate technical decisions against the applicable CableLabs specifications.

MERLIN must model the behavior of an actual DOCSIS CMTS as closely as reasonably possible within the approved simulator scope.

Do not introduce arbitrary assumptions where the specifications define behavior.

Ensure consistency across:

- Subcarrier spacing.
- Frequency allocation.
- Mixed-IUC configurations.
- Modulation orders.
- Pilot patterns.
- Excluded subcarriers.
- Resource allocation.
- Encoding and waveform generation.
- Canonical configuration.
- Rust and Python APIs.
- CLI behavior.
- Qt configuration and visualization.

Support any Qt development and additional functionality explicitly defined in the remaining OFCFG milestones.

Do not expand into unrelated DOCSIS 4.0 MAC-specific functionality unless it is explicitly part of the approved OFCFG development plan.

## 7. Multi-Agent Execution

Leverage multiple agents where supported and beneficial.

Independent agents may handle:

- Specification compliance review.
- Rust implementation.
- Python and CLI integration.
- Qt implementation and Save/Open integration.
- Independent test-vector validation.
- Regression testing.
- Documentation and traceability.
- Code review.

Parallelize independent tasks where practical.

The primary agent remains responsible for coordinating changes, resolving conflicts, validating integration and ensuring the complete implementation satisfies the architecture and requirements.

Do not allow agents to introduce competing implementations or duplicate scientific engines.

## 8. Git Commit Policy

Create focused, logically grouped local commits throughout development using:

`tools/git/git-save.sh`

Do not accumulate the entire implementation into one large commit.

Commit at meaningful implementation boundaries, including:

- Completed functional components.
- API integrations.
- Persistence and schema changes.
- Qt integrations.
- Test coverage.
- Documentation and traceability updates.
- Milestone acceptance and closure.

Use descriptive commit messages consistent with the repository's existing conventions.

For every commit, record:

- Commit message.
- Commit SHA.
- Associated milestone.
- Associated requirement and checklist identifiers.
- Validation performed.

Do not fabricate commit SHAs or test results.

Remain on MERLIN `master`. Do not create a pull request or push to a remote repository.

## 9. Regression Protection

Preserve all existing MERLIN functionality, including:

- Downstream simulation.
- Canonical upstream simulation.
- Measured-plan workflows.
- Existing saved-project formats.
- Legacy project compatibility.
- Existing Rust and Python public APIs.
- CLI workflows.
- Qt Workbench functionality.
- Existing user Workbench examples.

Verify that existing user Workbench examples remain loadable and inspectable through the appropriate application workflow.

Reuse existing scientific engines, shared components and repository-local development tools.

Do not introduce dependencies on resources outside the repository contrary to the established development policies.

## 10. Autonomous Problem Resolution

You are authorized to make reasonable implementation decisions necessary to complete the approved scope.

Do not stop to request approval for:

- Routine implementation decisions.
- Internal refactoring necessary for integration.
- Test failures that can be investigated and corrected.
- Documentation updates.
- Traceability corrections.
- Milestone transitions.
- Local Git commits.
- Selection of implementation order.
- Agent delegation.

When encountering an issue:

1. Investigate the root cause.
2. Review the specifications and architecture.
3. Implement an appropriate correction.
4. Re-run the relevant validation.
5. Document the resolution.
6. Continue development.

If an individual task is genuinely blocked, document the blocker and continue all other independent tasks rather than terminating the entire development effort.

Never bypass acceptance criteria to declare completion.

## 11. Final Completion Criteria

Do not conclude the development session until:

- All remaining OFCFG milestones have been addressed.
- All implementable checklist tasks are complete.
- All mandatory acceptance tests pass.
- Rust/Python/CLI parity is verified.
- Applicable Qt workflows are validated.
- Save/Open and backward compatibility are verified.
- Existing Workbench examples remain functional.
- Architecture and requirements traceability is complete.
- Acceptance evidence is linked.
- All completed changes are locally committed.
- The Git working tree is clean, excluding any documented pre-existing user changes.

Only genuine, unrecoverable blockers may prevent full completion. Document them explicitly.

## 12. Final Report

Upon completion of the entire OFCFG development plan, provide:

- Overall implementation status.
- Milestone-by-milestone completion status.
- Total checklist tasks completed and remaining.
- Test results.
- Specification compliance results.
- Regression results.
- Architecture and requirements traceability status.
- Every commit message and corresponding SHA.
- Remaining defects, limitations or blockers.
- Final Git branch and working-tree status.

**Begin implementation immediately. Continue autonomously through all remaining OFCFG milestones. Commit incrementally, validate continuously, and do not stop at intermediate milestones or request routine approvals. No remote pushes are authorized.**
