#!/usr/bin/env bash
# Fetches the private quiz (e-manuelb/lambdaria-quiz, branch main) into
# /opt/lambdaria/quiz, which the content import mounts read-only at /quiz.
#
# The deploy workflow runs it on the VM after install.sh, before the import
# (docs/deploy.md "The quiz"). Git runs in a pinned alpine/git container, so
# the VM needs nothing new, with:
#   - quiz-key, the deploy key install.sh made on the VM (read-only mount);
#   - github_known_hosts, GitHub's published host keys, with
#     StrictHostKeyChecking=yes: any other host key stops the fetch.
#
# The first time it clones main into a temporary directory inside the
# container and copies it into quiz/ only once the clone succeeded; after
# that it fetches main and resets to it.
#
# QUIZ_BEFORE (Unix seconds, or empty) picks an older quiz: the newest commit
# of main not after that time. The deploy sets it when it publishes a commit
# that main has already passed, so old content doesn't meet a newer quiz.
#
# Until the owner adds quiz-key.pub as a deploy key of lambdaria-quiz, GitHub
# refuses the key. That is expected, not an error: the script prints one
# warning, leaves quiz/ as it was (empty the first time) and exits 0, and
# the import then writes lessons only. Any other failure (a changed host
# key, no network, a broken clone) exits non-zero and fails the deploy.
#
# Nothing of the key is ever printed; git's own messages name no secret.
set -euo pipefail

# LAMBDARIA_DIR only for a local test of this script; the VM uses the default.
cd "${LAMBDARIA_DIR:-/opt/lambdaria}"

# The same pinned image as in install.sh; update both together
# (`docker buildx imagetools inspect alpine/git:<tag>`, copy its Digest).
git_image=alpine/git:v2.56.1@sha256:e4b3f90659bd0bb4f68a3ebbefe976ec5d7b65e9299ec7f11448ecb876b719ec
repo=git@github.com:e-manuelb/lambdaria-quiz.git
branch=main
before=${QUIZ_BEFORE:-}
if ! [[ "$before" =~ ^[0-9]*$ ]]; then
  echo "::error::QUIZ_BEFORE must be Unix seconds or empty"
  exit 1
fi

for file in quiz-key github_known_hosts; do
  if [ ! -s "$file" ]; then
    echo "::error::missing or empty $file; run install.sh first (docs/deploy.md)"
    exit 1
  fi
done
mkdir -p quiz

# Pulled first, so docker's own progress lines never mix with git's output.
docker pull --quiet "$git_image" >/dev/null

# Runs in the container, as root (ssh needs a user name for its uid). It
# gives every file to the user running this script afterwards (OWNER), and
# umask 022 keeps them readable by the import, which runs as the image's
# lambdaria user (uid 10001). `safe.directory` lets root's git work in
# quiz/, which that user owns.
# shellcheck disable=SC2016 # Expanded by the shell in the container.
inner='
set -eu
umask 022
git="git -c safe.directory=/quiz"
if [ -d /quiz/.git ]; then
  # An earlier deploy left a shallow clone: get the history once.
  if [ "$($git -C /quiz rev-parse --is-shallow-repository)" = true ]; then
    $git -C /quiz fetch --quiet --unshallow origin "$BRANCH"
  else
    $git -C /quiz fetch --quiet origin "$BRANCH"
  fi
  $git -C /quiz reset --quiet --hard "origin/$BRANCH"
  $git -C /quiz clean --quiet -ffdx
elif [ -n "$(ls -A /quiz)" ]; then
  echo "quiz/ is not empty and is not a clone; empty it by hand (docs/deploy.md)" >&2
  exit 2
else
  git clone --quiet --single-branch --branch "$BRANCH" "$REPO" /tmp/quiz
  cp -a /tmp/quiz/. /quiz/
fi
if [ -n "$BEFORE" ]; then
  commit=$($git -C /quiz rev-list -1 --first-parent --before="@$BEFORE" "origin/$BRANCH")
  if [ -z "$commit" ]; then
    echo "no quiz commit is as old as the deployed commit" >&2
    exit 3
  fi
  $git -C /quiz reset --quiet --hard "$commit"
fi
chown -R "$OWNER" /quiz
git -c safe.directory=/quiz -C /quiz log -1 --format="quiz at %h (%cs)"
'

# git's output goes to a file first, so an expected refusal can be reduced to
# one line. The file lives in a private temporary directory.
log_dir=$(mktemp -d)
trap 'rm -rf "$log_dir"' EXIT
status=0
docker run --rm \
  --volume "$PWD/quiz-key:/run/quiz/key:ro" \
  --volume "$PWD/github_known_hosts:/run/quiz/known_hosts:ro" \
  --volume "$PWD/quiz:/quiz" \
  --env "REPO=$repo" \
  --env "BRANCH=$branch" \
  --env "BEFORE=$before" \
  --env "OWNER=$(id -u):$(id -g)" \
  --env "GIT_SSH_COMMAND=ssh -i /run/quiz/key -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=/run/quiz/known_hosts" \
  --entrypoint sh "$git_image" -c "$inner" \
  >"$log_dir/git.log" 2>&1 || status=$?

if [ "$status" -eq 0 ]; then
  cat "$log_dir/git.log"
  exit 0
fi

# GitHub's two answers for a key that may not read the repository: a key it
# does not know at all, or a key known but not for this repository.
if grep -Eq 'Permission denied \(publickey\)|ERROR: Repository not found' "$log_dir/git.log"; then
  echo "::warning::The quiz deploy key is not authorized on e-manuelb/lambdaria-quiz yet; quiz/ was left as it was and the import writes lessons only (docs/deploy.md \"The quiz\")."
  exit 0
fi

cat "$log_dir/git.log" >&2
echo "::error::fetching the quiz failed (exit ${status}); nothing is imported"
exit 1
