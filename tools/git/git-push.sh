#!/usr/bin/env bash
#
# Copyright 2026 RAVEN contributors
# SPDX-License-Identifier: Apache-2.0
#
#
# Push a validated branch or delegate an explicit version/tag release.
# Release modes use VERSION; no mode overwrites remote history.

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd -- "${SCRIPT_DIR}/../.." && pwd)"
REMOTE="origin"
PUSH_STARTED_SECONDS=$SECONDS

# Report complete wrapper time, including validation and delegated releases.
# Return the original status so failed guards/tests still prevent the push.
report_push_time() {
  local status=$?
  local elapsed=$((SECONDS - PUSH_STARTED_SECONDS))
  printf '\nPush command total time (%s): %02dh %02dm %02ds (exit %d)\n' \
    "${PUSH_MODE:-branch}" "$((elapsed / 3600))" "$((elapsed / 60 % 60))" "$((elapsed % 60))" "$status" >&2
  return "$status"
}

# Print command usage to stdout without changing repository state.
# Arguments are unused unless described above; failures stop this script.
usage() {
  cat <<'EOF'
Usage: git-push.sh [MODE] [--dry-run] [--force] [--skip-test] [--resume] [--test-quick] [CLEANUP]

Modes (choose one):
  --master, --branch  Push main/master only (also the default).
  --tag-patch         Bump patch, validate, commit, tag and push.
  --tag-minor         Bump minor, validate, commit, tag and push.
  --tag-major         Bump major, validate, commit, tag and push.
  --tag TAG           Validate and push an existing tag at HEAD.
  --dry-run           Preview a release; no version edits, builds or push.
  --force             Allow a bump from an already published clean HEAD.
  --skip-test         Omit local Rust tests/smokes; retain other checks.
  --resume            Resume an exact interrupted bump; rerun checks.
  --clean-debug-build Clean eligible whole Cargo debug build trees (Linux).
  --force-clean-all   Clean eligible debug, release, editor and user caches (Linux).
  --clean-debug       Remove inactive Cargo debug test outputs before validation (Linux).
  --test-quick        Run representative tests; omit named sweep cases.

Release modes require clean master, matching VERSION metadata and origin.
--resume permits only the exact unstaged pending version/guide bump.
They atomically push master and only the selected tag; never publish directly.
Existing-tag mode does not bump, commit or create a tag.

Safety checks:
  - No pending changes, except exact version/guide edits with --resume.
  - The current branch must be main or master.
  - The origin remote must exist.
  - The local branch must not be behind or diverged from origin.
  - Documentation-only outgoing ranges skip the local build/test gate.
  - Other changes/releases default to the full local gate.
  - Explicit --skip-test omits local Rust tests/smokes only.
  - Branch, commit and working tree must stay unchanged during checks.
  - Force-push is never used.
EOF
}

# Print the supplied error to stderr and exit with status 1.
# Arguments are unused unless described above; failures stop this script.
die() {
  echo "ERROR: $*" >&2
  exit 1
}

PUSH_MODE=""
RELEASE_ARGS=()
DRY_RUN=0
FORCE_RELEASE=0
SKIP_TEST=0
TEST_QUICK=0
CLEANUP_MODE=""
RESUME_RELEASE=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --master|--branch|--tag-major|--tag-minor|--tag-patch|--tag)
      if [[ -n "$PUSH_MODE" ]]; then
        die "Choose only one push mode"
      fi
      PUSH_MODE="$1"
      case "$PUSH_MODE" in
        --tag-major|--tag-minor|--tag-patch)
          RELEASE_ARGS=(--bump "${PUSH_MODE#--tag-}") ;;
        --tag)
          if [[ $# -lt 2 ]]; then
            die "--tag requires vMAJOR.MINOR.PATCH"
          fi
          RELEASE_ARGS=(--tag "$2")
          shift ;;
      esac
      ;;
    --dry-run) DRY_RUN=1 ;;
    --force) FORCE_RELEASE=1 ;;
    --skip-test) SKIP_TEST=1 ;;
    --clean-debug|--clean-debug-build|--force-clean-all)
      [[ -z "$CLEANUP_MODE" ]] || die "Choose only one cleanup mode"
      CLEANUP_MODE="$1" ;;
    --test-quick) TEST_QUICK=1 ;;
    --resume) RESUME_RELEASE=1 ;;
    -h|--help) usage; exit 0 ;;
    *) die "Unknown argument: $1 (see --help)" ;;
  esac
  shift
done
trap report_push_time EXIT

if [[ "$SKIP_TEST" == 1 && "$TEST_QUICK" == 1 ]]; then
  die "Choose --skip-test or --test-quick, not both"
fi
if [[ "$RESUME_RELEASE" == 1 ]]; then
  case "$PUSH_MODE" in
    --tag-major|--tag-minor|--tag-patch) RELEASE_ARGS+=(--resume) ;;
    *) die "--resume requires --tag-patch, --tag-minor or --tag-major" ;;
  esac
fi
if [[ "$FORCE_RELEASE" == 1 ]]; then
  case "$PUSH_MODE" in
    --tag-major|--tag-minor|--tag-patch) ;;
    *) die "--force requires --tag-patch, --tag-minor or --tag-major" ;;
  esac
fi
if [[ ${#RELEASE_ARGS[@]} -gt 0 ]]; then
  if [[ "$SKIP_TEST" == 1 ]]; then
    RELEASE_ARGS+=(--skip-test)
  fi
  if [[ "$TEST_QUICK" == 1 ]]; then
    RELEASE_ARGS+=(--test-quick)
  fi
  if [[ -n "$CLEANUP_MODE" ]]; then
    RELEASE_ARGS+=("$CLEANUP_MODE")
  fi
  if [[ "$FORCE_RELEASE" == 1 ]]; then
    RELEASE_ARGS+=(--force)
  fi
  if [[ "$DRY_RUN" == 1 ]]; then
    RELEASE_ARGS+=(--dry-run)
  fi
  python3 "${SCRIPT_DIR}/push-release.py" "${RELEASE_ARGS[@]}"
  exit 0
fi
if [[ "$DRY_RUN" != 0 ]]; then
  die "--dry-run requires a release mode"
fi

if ! git -C "${PROJECT_DIR}" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  die "Project directory is not a Git working tree: ${PROJECT_DIR}"
fi

if [[ -n "$(git -C "${PROJECT_DIR}" status --porcelain)" ]]; then
  git -C "${PROJECT_DIR}" status --short >&2
  die "Working tree is not clean; commit or remove changes first"
fi

branch="$(git -C "${PROJECT_DIR}" branch --show-current)"
case "${branch}" in
  main|master) ;;
  "") die "HEAD is detached; check out main or master first" ;;
  *) die "Refusing to push branch '${branch}'; use main or master" ;;
esac

if ! git -C "${PROJECT_DIR}" remote get-url "${REMOTE}" >/dev/null 2>&1; then
  die "Remote '${REMOTE}' is not configured"
fi

python3 "${PROJECT_DIR}/tools/python/update_integration_doc.py" --write
if [[ -n "$(git -C "${PROJECT_DIR}" status --porcelain)" ]]; then
  die "Python integration guide refreshed; review and commit it before pushing"
fi

remote_base=""
remote_head="$(git -C "${PROJECT_DIR}" ls-remote --heads "${REMOTE}" "refs/heads/${branch}")"
if [[ -n "${remote_head}" ]]; then
  echo "Fetching ${REMOTE}/${branch}..."
  git -C "${PROJECT_DIR}" fetch "${REMOTE}" "${branch}"
  remote_ref="FETCH_HEAD"
  remote_base="$(git -C "${PROJECT_DIR}" rev-parse FETCH_HEAD)"

  if ! git -C "${PROJECT_DIR}" merge-base --is-ancestor "${remote_ref}" HEAD; then
    die "Local ${branch} is behind or diverged from ${remote_ref}"
  fi
else
  echo "Remote branch ${REMOTE}/${branch} does not exist; creating it."
fi

validated_commit="$(git -C "${PROJECT_DIR}" rev-parse HEAD)"
validation_scope="full"
if [[ -n "${remote_base}" ]]; then
  validation_scope="$(python3 "${SCRIPT_DIR}/docs_only.py" \
    --root "${PROJECT_DIR}" --base "${remote_base}" --head "${validated_commit}")"
fi
if [[ -n "$CLEANUP_MODE" ]]; then
  echo "Pre-push cleanup: $CLEANUP_MODE"
  if [[ "$CLEANUP_MODE" == --clean-debug ]]; then
    CLEANUP_MODE=--debug-test-outputs-only
  fi
  python3 -B "${PROJECT_DIR}/tools/maintenance/disk_cleanup.py" \
    --repo "${PROJECT_DIR}" "$CLEANUP_MODE" --apply
fi
if [[ "${validation_scope}" == "docs" ]]; then
  echo "Documentation-only outgoing commits; skipping local build/test checks."
else
  echo "Validating ${branch} before push..."
  CHECK_ARGS=()
  if [[ "$SKIP_TEST" == 1 ]]; then
    CHECK_ARGS+=(--skip-test)
  fi
  if [[ "$TEST_QUICK" == 1 ]]; then
    CHECK_ARGS+=(--test-quick)
  fi
  bash "${PROJECT_DIR}/scripts/check-before-push.sh" "${CHECK_ARGS[@]}"
fi
if [[ "$(git -C "${PROJECT_DIR}" rev-parse HEAD)" != "${validated_commit}" ||
      "$(git -C "${PROJECT_DIR}" branch --show-current)" != "${branch}" ||
      -n "$(git -C "${PROJECT_DIR}" status --porcelain)" ]]; then
  die "Branch, commit or working tree changed during validation; retry after saving"
fi
echo "Pushing checked commit ${validated_commit} to ${REMOTE}/${branch}..."
git -C "${PROJECT_DIR}" push --no-follow-tags --recurse-submodules=no --set-upstream "${REMOTE}" "${validated_commit}:refs/heads/${branch}"
