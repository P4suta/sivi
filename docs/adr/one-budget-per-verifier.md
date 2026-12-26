---
status: accepted
date: 2026-12-26
---
# Give each verifier its own time budget

## Context

A [candidate run](https://github.com/34dipity/sivi/actions/runs/51939344517/job/160586079628) stopped at Kani before the other verifiers ran.
The [previous deadline](https://github.com/34dipity/sivi/blob/dc5e4d392bf86c6fb94f40dc151a1075991bd34c/docs/adr/bounded-container-verification.md) left less time for verification after a slow image build.

## Decision

Bound image preparation first.
Start each verifier's clock when its image is ready.
Keep the engine reservation and container limits.
Run each hosted verifier in its own job and let every job finish.

After a local refusal, collect the remaining verdicts.
Stop on cancellation, exhaustion, or infrastructure failure.
A child process that runs out of memory leaves verification incomplete.

The [release gate](run-heavy-verification-at-the-release-gate.md) requires the complete suite and a check of the container boundary.
Keep the observed container records.

## Alternatives

One longer deadline saves repeated builds but lets one verifier consume the remaining time.

## Consequences

Independent jobs repeat setup.
A focused check can't qualify a release.

## Confirmation

Check that a refusal lets the next verifier run and that a deadline or memory limit stops the campaign.
Revisit the budgets if preparation cuts verification short.
