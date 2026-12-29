#!/usr/bin/env bash
# Audits the Cargo.lock of every module against the RustSec advisories. The
# database is fetched once and read from disk for the other lockfiles.
set -euo pipefail

fetch=()
failed=0
while IFS= read -r lock; do
  echo "::group::$lock"
  cargo audit "${fetch[@]}" --file "$lock" || failed=1
  fetch=(--no-fetch)
  echo "::endgroup::"
done < <(git ls-files '*Cargo.lock')

if (( failed )); then
  echo "::error title=cargo audit::a module links a crate with an advisory; see the groups above"
fi
exit "$failed"
