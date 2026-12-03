# 005. Server on an OCI ARM64 VM

- **Status:** Accepted
- **Date:** 2026-12-03

## Context

Hosting must fit a budget of US$ 5–10 a month, and the server needs room for
the game server, PostgreSQL and a reverse proxy.

## Decision

- The server runs on an Oracle Cloud (OCI) Always Free VM: shape
  `VM.Standard.A1.Flex` (Ampere A1, ARM64), 2 OCPUs, 12 GB RAM,
  Ubuntu 24.04, at no cost.
- Everything runs in Docker Compose under `/opt/lambdaria`, owned by the
  `deploy` user (SSH key only, no sudo).
- The VM and its network rules are defined in Terraform in a private
  infrastructure repository that only the owner changes.
- Hetzner was the first plan and was replaced by OCI.

## Consequences

- **Rule:** every image deployed to the VM must be `linux/arm64`. Build it on
  a native ARM runner (`ubuntu-24.04-arm`), never with QEMU emulation, which
  makes Rust builds very slow.
- The server image is `ghcr.io/e-manuelb/lambdaria-server:<commit SHA>`,
  built by the `image` job of `.github/workflows/deploy-staging.yml` from
  `crates/server/Dockerfile`.
- Always Free capacity is not guaranteed, so the daily database backup to
  Cloudflare R2 is mandatory once there is a database (planned).

## Links

- Spec, sections 4 and 12.5.
- PR #7 (OCI instead of Hetzner) and PR #10 (staging deploy).
- [Staging deploy notes](../deploy.md).
