---
name: common-commands
description: Maintain the repository's commonly requested command reference when the user repeats a workflow or asks to save or correct a command.
---

# Common command reference

Keep [docs/development/commands.md](../../docs/development/commands.md) as the
single quick reference. Check it before answering a recurring command request.
When the user asks to retain a command, or an existing entry becomes stale,
update the relevant entry and navigation within the authorized repository.

Verify the actual helper, arguments, working directory and available paths.
Keep recipes copyable and link the detailed owner guide for options and limits.
Distinguish launch-only commands from builds/tests, cleanup previews from apply,
and preparing a Git command from executing it. Do not add unrelated workflows
or infer permission to run a documented command.

For desktop/VM recipes, discover current DISPLAY/XAUTHORITY instead of storing
an expiring session path. Identify generated local launchers as optional;
provide a tracked-helper or direct-executable alternative for fresh checkouts.
For disk cleanup, follow the [cleanup skill](../disk-cleanup/SKILL.md), retain
preview as the first command and keep any removal explicitly scoped.

If a command cannot be verified, state its prerequisites and verification limit;
do not invent flags or report it executed. Validate changed shell syntax, local
links and skill discovery. Documentation alone does not require rebuilding the
application or exercising destructive, publishing or installation commands.

Use `MERLIN_PROJECT_ROOT` in maintained cd examples, guarded against an unset
variable and quoted for spaces. Link the local environment setup instructions.
First-time setup starts from the cloned checkout; do not require an unset root
variable to bootstrap itself. Never make CI or installed runtime depend on it.
