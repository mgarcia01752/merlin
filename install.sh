#!/usr/bin/env bash
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
# Dispatch explicit development setup; arguments/status are forwarded unchanged.
# No default install, compilation, system-wide application install or services.
set -euo pipefail
PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

# Explicit environment-only action: no package setup, downloads or builds.
if [[ "${1:-}" == --register-env ]]; then
  shift
  environment_help=false
  for environment_option in "$@"; do
    case "$environment_option" in
      --check|--dry-run|--replace) ;;
      --help|-h) environment_help=true ;;
      *) printf 'Unknown environment option: %s\n' "$environment_option" >&2; exit 2 ;;
    esac
  done
  if [[ "$environment_help" == true ]]; then
    printf '%s\n' 'Usage: ./install.sh --register-env [--check | --dry-run] [--replace]'
    exit 0
  fi
  exec python3 -B "${PROJECT_DIR}/tools/development/project_environment.py" \
    --project-id merlin --variable MERLIN_PROJECT_ROOT --root "${PROJECT_DIR}" "$@"
fi
if [[ "${1:-}" == "--install-pymerlin" ]]; then
  shift
  exec bash "${PROJECT_DIR}/scripts/python-api/install-local.sh" "$@"
fi
exec bash "${PROJECT_DIR}/scripts/install-development.sh" "$@"
