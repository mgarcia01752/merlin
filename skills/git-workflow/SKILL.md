---
name: git-workflow
description: Prepare commits and guarded pushes for DOCSIS OFDM Channel Sim using its local helpers, including change inspection and the required pre-push validation gate.
---

# Git workflow

End each handoff that has changes to save, including documentation and skill
edits, with a ready-to-run `tools/git/git-save.sh --commit-msg` command. Review the complete
pending scope first and keep every message line within 60 characters. This is
command preparation only; do not execute a commit or push unless explicitly asked.

Provide a plain save command by default. The helper refreshes the generated
guide and stages all non-ignored changes. Include `--test` or `--lint-checker`
when requested. Combining both runs [focused software QA](../coding-style/SKILL.md#python-software-qa)
once before staging. A requested check failure blocks the commit.

Before a commit message, inspect git status --short, git diff --stat, git diff,
staged changes and every untracked file. git-save stages all non-ignored files.
Preserve private inputs under ignored docs/development/local/ and never stage
Cargo caches. Track reviewed feature plans and validation summaries under
docs/development/features/ and link them from its index.

When a tool creates a project-local cache, build output or temporary workspace,
check whether a tracked `.gitignore` already covers it. Add a narrowly scoped
directory rule if needed, even when the tool writes its own ignore file or the
developer has a global exclusion. Use a leading slash for root-only outputs
and a trailing slash for directories. For example, `.ruff_cache/` covers Ruff
caches at any depth. Verify the rule with `git check-ignore -v -- <path>` and
check for tracked contents with `git ls-files -- <directory>`. Preserve source,
fixtures and required artifacts. Review any tracked matches separately before
changing their tracking status.

At feature completion and whenever the user asks for commit-msg, review
`docs/architecture.md` and `docs/development/checklist.md` against the complete
pending change scope. Update affected ownership, contracts, status and next steps
before supplying the command. Check items only when implementation and supporting
validation are complete; record partial progress without checking combined items
early. If no architecture or checklist change is needed, leave them unchanged.
Verify the task-linked design record follows coding-style's per-task design
requirements and reflects the completed implementation/validation.
Inspect the final diff again so the message includes any documentation updates.

Unified Qt focused commits use [Level 1 risk-based validation](../../docs/development/features/unified-qt-workbench/testing-strategy.md),
including all affected consumers for the listed high-risk contracts. Record
executed checks and explain unexecuted/not-required or deferred checks. Official
UIU completion still requires Level 2 and milestone/final acceptance Level 3.
Do not invoke a full push/release gate for every local save; those existing
gates remain unchanged when a push/release is actually authorized.

Use tools/git/git-save.sh --commit-msg with one double-quoted multiline argument.
For ordinary commits use Feature:, BugFix: or Documentation:, imperative summary and - detail lines,
including - Tests:. Keep every message line at most60characters.
Tagged release commits use `Release MERLIN <tag>`, a blank line, change bullets
and a final `- Tests:` line under the [release skill](../toolkit-release/SKILL.md).
Provide a command unless the user explicitly authorizes execution; start command
blocks with cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&.

Use tools/git/git-push.sh for pushes. Plain push requires clean main/master,
origin and nondiverged ancestry. The helper automatically skips the local
build/test gate only when every outgoing commit changes root README.md, Markdown
under docs/, or approved documentation images under docs/images/. A code change
reverted later in the outgoing range still disqualifies the automatic skip.
When preparing an ordinary branch push, apply the
[local test scope](../development-workflow/SKILL.md#choose-local-tests-by-change-scope)
to **all outgoing commits**. For a presentation-only range, run the affected UI
checks and include `--skip-test` in the proposed push command. For prose-only
skill edits outside the automatic documentation allowlist, validate the skills
and likewise include `--skip-test`. A final docs commit does not narrow the
scope of earlier outgoing backend changes.
Initial pushes, mixed changes and all tag/releases default to the full gate.
User-authorized `--skip-test` omits only local Rust tests and simulation smokes;
retain tooling tests, version/style/Clippy, release build and Git guards. Report
the omitted checks explicitly. Git inspection failures stop the push. GitHub CI is
unchanged. The captured commit and clean tree must remain unchanged throughout.
The default local gate schedules Rust tests with `scripts/test-local.sh all`,
four nextest processes by default; `MERLIN_TEST_THREADS` overrides the budget.
Preserve doctests/example/analysis coverage and serialized timing-sensitive
cases. Qt remains separate; hosted native validation uses the same pinned runner.
Master and Release share validation through ci.yml; release-only compilation
and packaging do not replace tests or security gates.
Do not bypass Git guards or use Git force-push. No feature-branch push is authorized
by the helper. Use toolkit-release for explicit version/tag modes.

A new empty repository needs its initial reviewed commit and origin before a
push can succeed. Do not create either merely because tooling was requested.

Explicit `--resume` with a bump mode accepts only a complete, exact unstaged
version-and-guide candidate reconstructed from HEAD. It reruns selected checks and
finishes the same version without resets or a second bump. Reject unrelated,
staged, partial, redirected or mismatched files. Use `--tag` after a release
commit/tag exists; `--force` never serves as dirty-tree recovery. Commit source
and helper changes separately before leaving only the pending version/guide edits.

Explicit `--test-quick` selects the reviewed local subset via
`tools/testing/quick-tests.json`, skipping 21 named expensive sweep cases while
retaining representative recoveries and other tests. Keep doctests, preparation
example, analysis-only checks, release smokes, static/tooling checks and Git
guards. Full remains default; hosted CI is unchanged. Reject combining it with
`--skip-test`; preserve the selected mode through `--resume` and printed retry
commands. Report omissions and do not equate subset success with full coverage.

## Mandatory downstream Python guide

`tools/python/update_integration_doc.py` is the separate guide generator. Save
and ordinary push invoke `--write`; a plain push stops if that produces an
uncommitted change. Bump releases refresh the guide with the new VERSION and
include it in the validated release commit. Exact `--resume` recognizes the
generated guide as well as version metadata, reconstructed from committed
inputs. Existing-tag retries and dry runs check without writing; stale guides
and generator failures block pushes even with test omission or docs-only
classification. Edit the tracked template rather than generated Markdown.
Do not manufacture publication status, artifact checksums or platform evidence.
See docs/development/features/high-level-api/requirements.md#mandatory-downstream-installation-document-maintenance.
