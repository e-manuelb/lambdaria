#!/usr/bin/env bash
# Writes the SSH settings for the host `staging` from SSH_HOST, SSH_USER,
# SSH_KEY and SSH_KNOWN_HOSTS (GitHub secrets). The values go only into
# files, never into the log. StrictHostKeyChecking=yes refuses any host key
# other than the one in SSH_KNOWN_HOSTS.
set -euo pipefail

install -m 700 -d ~/.ssh
install -m 600 /dev/null ~/.ssh/staging_key
printf '%s\n' "$SSH_KEY" > ~/.ssh/staging_key
printf '%s\n' "$SSH_KNOWN_HOSTS" > ~/.ssh/known_hosts
{
  echo "Host staging"
  echo "  HostName ${SSH_HOST}"
  echo "  User ${SSH_USER}"
  echo "  IdentityFile ~/.ssh/staging_key"
  echo "  IdentitiesOnly yes"
  echo "  StrictHostKeyChecking yes"
  echo "  UserKnownHostsFile ~/.ssh/known_hosts"
  echo "  LogLevel ERROR"
} > ~/.ssh/config
chmod 600 ~/.ssh/config
