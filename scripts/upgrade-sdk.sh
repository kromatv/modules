#!/usr/bin/env bash
# upgrade-sdk.sh TO OUT
#
# Moves this repository to the SDK version or tag TO, and leaves in OUT the patch
# and the text of the pull request that proposes it. OUT is not written when the
# SDK is already that one, or a later one.
set -euo pipefail

out=$2
from=$(jq -r '.dependencies["@kromatv/sdk"]' package.json)
to=$(bun pm view "@kromatv/sdk@$1" version)
if [[ $(bun -e 'console.log(Bun.semver.order(process.argv[1], process.argv[2]))' "$to" "$from") != 1 ]]; then
  echo "Nothing to upgrade: this repository is on $from, and $1 is $to."
  exit 0
fi

notes=$(mktemp -d)/notes.md
checked='passes on it'
bun run kroma upgrade --to "$1" --notes "$notes" || checked='does not pass on it yet'
# The shared crates belong to no module, so the check above leaves their lock as it was.
cargo metadata --manifest-path modules/lib/Cargo.toml --format-version 1 >/dev/null

if [[ ! -f $notes ]]; then
  [[ $checked == 'passes on it' ]] || exit 1
  echo 'Nothing to upgrade.'
  exit 0
fi

version=$(jq -r '.dependencies["@kromatv/sdk"]' package.json)
mkdir -p "$out"
git diff --binary >"$out/sdk.patch"
{
  echo "\`kroma upgrade\` moved every module to \`@kromatv/sdk\` $version. \`kroma check\` $checked."
  echo
  echo "GitHub waits for a person before it runs the checks of a pull request a workflow opened: select **Approve workflows to run** below."
  echo
  cat "$notes"
} >"$out/body.md"
echo "version=$version" >>"${GITHUB_OUTPUT:-/dev/stdout}"
