#!/usr/bin/env bash
# propose-sdk.sh VERSION FROM
#
# Opens the pull request that `upgrade-sdk.sh` prepared in FROM. Only what an
# upgrade writes is taken from the patch. Needs GH_TOKEN and GH_REPO.
set -euo pipefail

version=$1
from=$2
branch=build/sdk-$version
title="build: move to @kromatv/sdk $version"

[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || {
  echo "::error::$version is not a version"
  exit 1
}
if [[ $(gh pr list --head "$branch" --state all --json number --jq length) != 0 ]]; then
  echo "$version was already proposed."
  exit 0
fi

git switch --create "$branch"
git apply --index \
  --include=package.json --include=bun.lock --include='modules/*/Cargo.lock' \
  --include='modules/*/points/*.json' --include='modules/*/ui/src/api.gen.ts' \
  "$from/sdk.patch"
git -c user.name='github-actions[bot]' \
  -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
  commit --message "$title"
git push --force origin "$branch"
gh pr create --base main --head "$branch" --title "$title" --body-file "$from/body.md"

# A push made with a workflow's own token starts no other workflow.
gh workflow run ci.yml --ref "$branch"
