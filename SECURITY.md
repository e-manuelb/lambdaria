# Security policy

## Reporting a vulnerability

Please report vulnerabilities **privately**, through GitHub Security
Advisories: open the repository's **Security** tab and choose **Report a
vulnerability** (<https://github.com/e-manuelb/lambdaria/security/advisories/new>).

Do not open a public issue, pull request or discussion about a vulnerability
before it is fixed.

A useful report says what is affected, how to reproduce it and what an
attacker could do with it.

## Supported versions

Lambdaria is pre-alpha and has no releases yet. Only these are supported:

| Version | Supported |
|---|---|
| `main` | yes |
| Staging (`staging.lambdaria.dev`, `api-staging.lambdaria.dev`), which runs `main` | yes |
| Anything older | no |

## Scope

In scope: the code in this repository and the staging deployment built from
it. Please do not run load tests or automated scanners against staging, and
do not access other people's data.
