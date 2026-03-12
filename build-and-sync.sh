#!/usr/bin/env bash
set -euo pipefail

profile="${1:-release}"
if [[ "$profile" != "release" && "$profile" != "debug" ]]; then
  echo "usage: ./build-and-sync.sh [release|debug]" >&2
  exit 1
fi

project_root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cli_root="$project_root/cli"
skill_scripts="$project_root/msa-analysis/scripts"
target_dir="$profile"
src="$cli_root/target/$target_dir/msa-analysis-cli"
dst="$skill_scripts/msa-analysis-cli"

pushd "$cli_root" >/dev/null
if [[ "$profile" == "release" ]]; then
  cargo build --release
else
  cargo build
fi
popd >/dev/null

if [[ ! -f "$src" ]]; then
  echo "Built binary not found: $src" >&2
  exit 1
fi

cp "$src" "$dst"
chmod +x "$dst"
echo "Synced POSIX binary to $dst"
