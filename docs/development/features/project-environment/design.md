# DEV-ENV-01: persistent development checkout root

## Architecture and owner map

The installer derives the physical checkout root from its own location. A local
standard-library Python helper owns per-user environment files and marked Bash
startup blocks, backed up before replacement. Runtime/build helpers keep their
existing independent root discovery. No dependency install, build, cleanup,
publication or application installation is part of environment-only registration.

| Owner | Disposition |
| --- | --- |
| Root install.sh | Extend with environment-only registration dispatch. |
| Existing development setup | Register after success; inspection modes remain read-only. |
| Local project_environment.py | Add parameterized, independently usable mechanism and fixture tests. |
| Maintained command/setup guides and skills | Replace workstation cd examples with the namespaced variable. |
| User Bash configuration | Add/update only marked blocks for the selected project; preserve unrelated bytes. |

## REQ-DEV-ENV-01

Setup MUST register a project-specific checkout-root variable, use safely quoted
paths, preserve other project variables and user startup content, and avoid
duplicate hooks. Conflicting roots MUST require explicit replacement. Check and
dry-run MUST perform no writes, package actions or network activity. Existing
checkouts MUST support registration alone. The installer MUST explain how the
current shell loads the variable and how future Bash sessions load it.

Architecture owner: the map above. Acceptance: temporary-home repeated/conflict,
quoting, login/interactive shell, no-write and failure tests plus installer tests;
then explicitly authorized real-account registration and fresh-shell verification.

## Checklist

The [official checklist](../../checklist.md#task-dev-env-01) owns DEV-ENV-01 status; this record does not duplicate it.

Performed checks and execution limits are recorded in the validation section below.

## Exact implementation owners

| Files | Responsibility |
| --- | --- |
| `install.sh, scripts/install-development.sh` | Dispatch environment-only requests and post-success registration. |
| `tools/development/project_environment.py` | Own exports, checked startup changes and private backups. |
| `tools/development/tests/test_project_environment.py, tools/development/tests/test_setup.py` | Exercise the mechanism and real installer dispatch with temporary homes. |
| `docs/development/commands.md, project-environment.md and setup.md; skills/common-commands/SKILL.md` | Own portable commands and setup contract. |

## Validation

Acceptance completed 2026-12-01: 10 environment, 4 setup pass, with no failures/skips. Existing installer/bootstrap behavior,
syntax and documentation checks pass. Authorized user registration and fresh
login/interactive Bash loading pass; a repeat leaves startup files unchanged.
No dependency setup, application build, installation, push or publication was run.
Exact performed checks, source hashes and platform limits are in the
[validation record](validation.json).

## Command documentation follow-up

The maintained command guide now includes current-terminal environment loading
and uses MERLIN_PROJECT_ROOT explicitly for launcher, executable, Qt library,
plugin and QML paths. The Qt setup recipe uses the same SDK root; the Git guide
describes the registered checkout rather than a workstation-specific directory.
This clarifies REQ-DEV-ENV-01 without changing installer/runtime behavior or
reopening completed tasks. Acceptance uses shell syntax, environment-loading and
local file/link checks; application builds and simulation suites are unnecessary.
