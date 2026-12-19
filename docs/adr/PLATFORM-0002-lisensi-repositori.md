# PLATFORM-0002: Do not relicense the repository without rights-holder authorization

- Status: Blocked pending external authorization
- Date: 2026-12-19
- Related task: P-003 (PLATFORM Charter v2.0.0)

## Context

PLATFORM Charter v2 requests an Apache-2.0 repository license. The current root `LICENSE` is GNU GPL version 3, and the repository contains substantial code from multiple contributors and agents. The available repository metadata and local checkout do not establish that all relevant copyright holders authorized a change or dual license.

## Decision

Do not replace or remove the existing GPL-3.0 license on the basis of the task prompt alone. Preserve current notices until an authorized rights holder documents the intended licensing and confirms the rights needed for the change. Track the external decision in [issue #220](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/220).

## Consequences

- P-003 cannot be fully accepted until the rights question is resolved and the repository license is updated only if authorized.
- This decision does not establish that all third-party obligations are met; release and distribution audits remain separate work.
- No source files or license notices are changed by this ADR.
