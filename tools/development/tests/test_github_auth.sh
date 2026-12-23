#!/usr/bin/env bash
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
# Exercise development setup with isolated Git files and simulated host tools.
# Run as a normal user without arguments. Any unexpected command or result fails.
set -euo pipefail
root="$(cd "$(dirname "$0")/../../.." && pwd)"
mkdir -p "$root/docs/development/local"
work="$(mktemp -d "$root/docs/development/local/git-setup.XXXXXX")"
trap 'rm -rf -- "$work"' EXIT
cd "$work"
export HOME="$work" GIT_CONFIG_GLOBAL="$work/.gitconfig" GIT_CONFIG_NOSYSTEM=1
export PATH="$work/bin:/usr/bin:/bin"
mkdir -p bin scripts local/cargo/bin
cp "$root"/{install.sh,rust-toolchain.toml} .
sed 's|^source /etc/os-release|ID=ubuntu; VERSION_ID=24.04; PRETTY_NAME=Test|' \
  "$root/scripts/install-development.sh" > scripts/install-development.sh
for tool in bin/python3 scripts/cargo-local.sh local/cargo/bin/rustup; do
  ln -s /bin/true "$tool"
done
printf '%s\n' '#!/bin/bash' 'echo "install ok installed"' > bin/dpkg-query
cat > bin/gh <<'GH'
#!/bin/bash
echo "$*" >> "$HOME/calls"
case "$*" in
  'auth status --hostname github.com') test -e "$HOME/session" ;;
  'auth login --hostname github.com --git-protocol https --web') touch "$HOME/session" ;;
  'auth setup-git --hostname github.com') test -e "$HOME/session" && test ! -e "$HOME/fail" ;;
  *) exit 2 ;;
esac
GH
chmod +x bin/{gh,dpkg-query}
git config --global user.name Original
git config --global color.ui auto
setup=(bash install.sh --development)
"${setup[@]}"
"${setup[@]}" --github-auth --configure-git --dry-run
[[ ! -e calls && "$(git config --global user.name)" == Original ]]
if "${setup[@]}" --github-auth --check; then exit 1; fi
if "${setup[@]}" --github-auth </dev/null; then exit 1; fi
[[ ! -e session && "$(grep -c '^auth status ' calls)" == 2 ]]
script -qec 'bash install.sh --development --github-auth --git-defaults' /dev/null
[[ "$(git config --global user.name)" == Original ]]
[[ "$(git config --global core.editor)" == vi ]]
"${setup[@]}" --github-auth --configure-git
"${setup[@]}" --github-auth --configure-git --check
[[ "$(grep -c '^auth login ' calls)" == 1 && "$(grep -c '^auth setup-git ' calls)" == 2 ]]
[[ "$(git config --global --get-all user.name)" == 'Maurice Garcia' ]]
[[ "$(git config --global --get-all user.email)" == mgarcia01752@outlook.com ]]
[[ "$(git config --global user.useConfigOnly)" == true ]]
[[ "$(git config --global pull.ff)" == only ]]
[[ "$(git config --global fetch.prune)" == true ]]
[[ "$(git config --global diff.algorithm)" == histogram ]]
[[ "$(git config --global color.ui)" == auto ]]
touch fail
if "${setup[@]}" --github-auth; then exit 1; fi
echo 'Git defaults and GitHub setup passed'
