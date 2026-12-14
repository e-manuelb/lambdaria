#!/usr/bin/env bash
# Is the commit to deploy still the head of main?
#
#   SHA=<commit> GITHUB_REPOSITORY=<owner>/<repo> .github/scripts/deploy-is-head.sh
#
# Prints `fresh=true` or `fresh=false` as its last line, for $GITHUB_OUTPUT.
# deploy-staging runs once per `ci` run on main, and the `ci` run of an
# older commit can finish after main has moved on. Its image has an older
# content/ than the quiz the VM fetches (always the newest quiz main), so
# the import may refuse the pair; and it would put staging back in time
# anyway. So a commit that is no longer the head is skipped with a warning:
# the run of the newer commit deploys it.
#
# A failure to read the head fails the script (exit 1): skipping silently
# could hide a broken deploy forever.
set -euo pipefail

if [ -z "${SHA:-}" ] || [ -z "${GITHUB_REPOSITORY:-}" ]; then
  echo "::error::SHA and GITHUB_REPOSITORY must be set"
  exit 1
fi

url="https://github.com/${GITHUB_REPOSITORY}.git"
# --exit-code: a missing branch is a failure too, not an empty answer.
if ! answer=$(git ls-remote --exit-code "$url" refs/heads/main); then
  echo "::error::could not read the head of main from ${url}"
  exit 1
fi
head=$(awk '$2 == "refs/heads/main" { print $1 }' <<< "$answer")
if ! [[ "$head" =~ ^[0-9a-f]{40}$ ]]; then
  echo "::error::unexpected answer from git ls-remote for main: ${answer}"
  exit 1
fi

if [ "$head" = "$SHA" ]; then
  echo "${SHA} is the head of main."
  echo "fresh=true"
else
  echo "::warning::Skipping the staging deploy of ${SHA}: main is now at ${head}; the run of the newer commit deploys it."
  echo "fresh=false"
fi
