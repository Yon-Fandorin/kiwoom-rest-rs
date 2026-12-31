---
name: kiwoom-api-maintainer
description: >-
  Check the public Kiwoom REST and WebSocket guides for changes, assess their
  impact on this SDK and implement authorized contract updates with mock tests.
  Includes account and order contracts. Never access accounts, query balances
  or submit orders.
metadata:
  version: "1.0.0"
---

# Kiwoom API Maintainer

A check permits public documentation review and private evidence collection only.
An SDK update request (including `업데이트`) also covers contract changes, mock
tests, docs and a baseline refresh once the conditions below are met. Respect
any narrower scope.

- Never read app keys or other credentials or call broker endpoints.
- Write contracts independently from public primary sources. Never copy or
  transform official SDK or tool code, samples or schemas.
- Require explicit approval for each commit, push, tag, publication or recurring automation.

## Work through the diff

Follow [source tracking](references/source-tracking.md). Keep captures and review
history in the ignored `local/api-maintenance` directory. Compare a full capture
with the [baseline](api-guide-baseline.json). Report coverage gaps. A failed or
partial capture cannot establish removal.

Work only on IDs in `added`, `table_changed`, `rerouted` or `removed_candidates`
within scope. Do not investigate how the stored hashes arose or audit the whole
repository. For each ID, check its detail page, notices and error guidance against
the [inventory](../../../crates/kiwoom-domain/api-inventory.json) and code.
On an update, follow the [edit steps](references/contract-maintenance.md) as
soon as the evidence is clear. Fix and test that ID before moving on. Report
uncertain cases and continue with the next ID.

## Update safeguards

Preserve broker fields, raw strings, provenance and precision. Keep
`WritePolicy::Deny` as the default. Require explicit opt-in before validation,
token acquisition or transport. Never paginate or automatically retry financial requests.

Run the [final checks](references/contract-maintenance.md#finish-an-update).
Refresh the baseline only from a complete, reviewed public capture with no
unresolved candidates or coverage gaps. Never refresh on a check alone.

Report in Korean unless requested otherwise. Include source URLs, coverage,
added, missing and rerouted IDs, contract impact, changed symbols, checks and
unresolved questions. Distinguish verified changes from candidates and mock
results from server observations.
