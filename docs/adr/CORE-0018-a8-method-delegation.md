# ADR CORE-0018: A.8 method implementation is delegated; CORE retains the non-method mandate

- **Date:** 2026-12-19 (UTC)
- **Status:** accepted
- **Owner:** CORE

## Context

Charter v2.0.0 (A.8, B.8) assigns CORE the entire A.8 method registry: roughly 122 P1 and 161 P2 identifiers, each requiring literature research, engine dispatch, catalogue metadata, oracle fixtures, and per-method literature notes (`docs/literature/<module>.md`). The charter's Definition of Done (B.14 item 2) makes a full P1 set a release gate.

The repository owner decided on 2026-12-19 to move that body of work to a separate dedicated A.8 agent working in the same repository. Evidence that this track already exists in the repository: branch `arena/b4574895-statistik-sikikaaaa` with PR #208 ("Implement categorical crosstab association", `general.crosstabs.association`) and `docs/blockers/core-method-registry.md`, which maps every A.8 P1 identifier to a technical blocker.

A CORE session that duplicates that work would create conflicting edits in `stat-engine` dispatch and registry statuses, and would violate A.5's one-task-per-PR discipline on both sides.

## Decision

1. This CORE session does not author statistical method implementations, does not edit per-method catalogue status (`planned`/`implemented`), does not alter `stat-engine` method dispatch, and does not write per-method literature notes or per-method oracle fixtures.
2. All other CORE obligations continue unchanged: `stat-linalg`, `stat-data` and file codecs, data manipulation and history, `stat-lang` infrastructure, the FFI/UniFFI surface, `validate_request` and error shapes, model/project interoperability, sample datasets, non-method quality gates, audits, and reporting.
3. Ledger bookkeeping: a task whose acceptance is reachable only through A.8 method code is marked `BLOCKED_EXTERNAL` with the delegation as its evidence. A mixed task is split into serial sub-tasks (`C-0xx.n`) so the non-method part stays executable; the method part becomes a `BLOCKED_EXTERNAL` sub-task.
4. `BLOCKED_EXTERNAL` in the LEDGER records an ownership decision, not a technical impossibility. Every task boundary re-reads the directive; if the owner returns the method mandate to CORE, the statuses revert to `TODO`.
5. Registry-adjacent code that is not per-method dispatch (for example the `validate_request` guard layer over slot/measure contracts, ADR CORE-0019) stays with CORE, because it consumes descriptors without deciding any method's status.

## Consequences

- B.14 item 2 (all P1 ids `implemented`) and the method portions of item 5 cannot be satisfied by this track. `FINAL_REPORT.md` must state which DoD items were met, delegated, or left open, and must not claim a completed method engine.
- `list_methods()` keeps returning 121 P1 identifiers with honest statuses. The missing P2 catalogue entries (`C-002.1`) belong to the delegated agent, since adding them would require deciding the P2 inventory that agent owns.
- Shared engine surfaces remain a merge-conflict risk if both tracks touch `stat-engine` concurrently. This track therefore keeps changes outside `stat-engine` dispatch; `stat-ffi` guard work touches validation code paths only.
