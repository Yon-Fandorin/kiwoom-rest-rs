# Contract updates

For each ID, privately record the URL, verified change, affected symbols,
decision, checks and gaps. Skip cosmetic changes. Flag breaking changes to
routes, fields, meanings, pagination or ACKs. If sources conflict, report the
gap and preserve the contract. Never infer aliases, taxes or historical FX.

`D` means `crates/kiwoom-domain/src`, `C` means `crates/kiwoom-client`.
Open `contract_evidence` and `test_evidence` from the
[inventory](../../../../crates/kiwoom-domain/api-inventory.json) at their named
symbols. For a new ID, follow a neighbor in its group. For a group move, update
the inventory group and URL, guide links and any affected path mappings.

| Area | Example under `D/` and type declarations | Mock in `C/tests/<area>.rs` |
| --- | --- | --- |
| accounts | `accounts/domestic/balances.rs` · structs and `validate` | `mock_ka00001_contract`, `wire_bindings!` |
| analytics | `analytics/domestic_rankings/market_activity.rs` · `endpoint!` | `contract!` with field/key pairs |
| charts | `charts/domestic.rs` · `request!`, `raw_row!`, `response!` | `contract_test!`, `fixture`, `wire_bindings!` |
| market | `market/domestic/instruments.rs` · `stock_request!`, `fields!`, `collection!` | `contract!` with a typed closure |
| orders | `orders/domestic.rs` · `request!`, `response!` | `read_case!` or `write_case!`, `rejects_before_io!` |
| products | `products/elw.rs` · `stock_request!`, `fields!`, `response!` | `contract!`, `assert_fields!` |
| ws | `ws/realtime/payloads/domestic.rs` · `values!` or `ws/conditions/requests.rs` · `session_contract!` | `realtime.rs` or `conditions.rs`, both use `contract!` |

## Add a response field

1. Edit the response, row or feed declaration. Check which IDs share the type.
   Preserve wire keys, optionality, raw strings and unknown fields (`extra` or
   `unknown_fids`). Use `Decimal` for numeric money and quantities.
2. Add a distinct synthetic value to the cited mock and assert the named field
   against its wire key. Test omission separately from zero and empty values.
   For `ka10081`, edit both `fixture` in `mock_ka10081` and `wire_bindings!` for
   `Ka10081Response` or the shared `DomesticPeriodRow` in `C/tests/charts.rs`.
3. Run the mock. Note user-visible changes in Korean in `CHANGELOG.md` under
   `[Unreleased]`. Leave routes and counts alone.

## Add a REST API

1. In `D/<area>/<topic>.rs`, define the request, rows, response and `validate`
   using the area's macros or `D/<area>/validation.rs`. Link each type to
   `https://openapi.kiwoom.com/guide/apiGuideContents/<group>/<id>`.
   If the guide specifies neither length nor allowed values for an optional
   request field, allow omission and follow neighboring APIs in the same area
   for empty or whitespace-only strings without inventing constraints.
2. Re-export types with `pub use` through parent modules up to `D/<area>.rs`.
   Domestic market types pass through `D/market/domestic.rs`, for example.
3. Add `(id, path)` to `CONTRACTS` in `D/registry/<area>.rs`. In
   `D/registry/orders.rs` use `READ_CONTRACTS` for queries and `WRITE_CONTRACTS`
   for financial changes, even on a shared path.
4. If `scripts/check_api_inventory.py` exists, map new paths in `HTTP_GROUPS`
   and extend `validate_catalog`'s `allowed_groups` for new groups as needed.
5. Import types in `C/src/rest/<area>.rs`. Use `read!(id, Request, Response, "/path")`
   or `mutation!` with the same arguments for writes. These macros in
   `C/src/rest.rs` call `read_pages` or `write_once`.
6. Add the mock above in `C/tests/<area>.rs`. Check validation, ID, path, body
   and both typed and raw results. For writes prove default denial before validation,
   token acquisition or I/O and one attempt on opt-in, even on auth failure.
   For each new financial write, add the request type to the `cases` array in
   `financial_requests_reject_unknown_fields` in `C/tests/orders.rs` and update
   the array length.
7. [Register the ID](#register-each-new-id).

## Add a realtime feed

1. Map FIDs with `values!` in `D/ws/realtime/payloads/domestic.rs` or `us.rs`.
   Re-export in `D/ws/realtime/payloads.rs` and `D/ws/realtime.rs`. Add
   `(Variant, "ID", Values)` to `payloads!` for `CONTRACT_IDS`, `RealtimeType`
   and `decode_payload`.
2. Check `SubscriptionEntry::{domestic, all_instruments, us_market}` in
   `D/ws/subscription.rs` and `validate_group` in `D/ws/subscription/group.rs`.
   Link the guide on the payload and shared types in both subscription files
   and `D/ws/realtime/frame.rs`.
3. In `C/tests/realtime.rs` test `decode_realtime`, ordered FIDs, REG and REMOVE
   with `contract!` and field mappings with `named_bindings!`.
   [Register each feed](#register-each-new-id) once. Shared operations add no IDs.

## Add a condition search

1. In `D/ws/conditions/requests.rs` update `CONTRACT_IDS` and `ConditionService`,
   add the request, `validate`, `encode` and `session_contract!`.
2. In `D/ws/conditions/responses.rs` add `row!`, `response!` (or `clear_response!`)
   and `decoder!` with matching services. Update `ConditionFrame` links,
   re-export types and decoder in `D/ws/conditions.rs` and correct the counts
   there and on `CONTRACT_IDS`.
3. For a new service, add its `trnm` to the allowlist in `C/src/runtime/ws/transport.rs`
   and test sending it in `C/src/runtime/ws/transport/tests.rs`.
   Add a named `WsSession` method using `self.call(request)` in `C/src/ws/calls.rs`.
   In `C/tests/conditions.rs` extend `contract!`, `row_coverage!`, `named_row!`
   where applicable and `named_condition_methods_send_typed_requests_and_return_wire_evidence`.
4. For continuous searches check `decode_condition_realtime` in
   `D/ws/conditions/notifications.rs` and ACK, cancellation and replay in
   `C/src/runtime/ws/recovery/{configuration,subscriptions,reconnect}.rs`.
   Test changes in `C/tests/ws_session.rs` and `C/tests/ws_recovery.rs`.
5. [Register the ID](#register-each-new-id).

## Register each new ID

1. For WebSocket, if `scripts/check_api_inventory.py` exists, update
   `DOMESTIC_FEEDS`, `US_FEEDS` or `RPC_IDS` and check `special_group`.
2. Add one line to `crates/kiwoom-domain/api-inventory.json` with the exact
   case-sensitive ID, market, `public_guide_group`,
   `https://openapi.kiwoom.com/m/guide/apiguide/<group>/<id>`, transport
   (`http` or `websocket`) and safety (`read_only` for queries and WebSocket,
   `mutation` for financial writes, `oauth` for tokens).
   Only `"status": "typed_mock_tested"` and `"live_verified": false` pass.
   Cite the request or feed type and mock as repository-relative `path.rs#symbol`
   in `contract_evidence` and `test_evidence`. Only `kt03313` has a fieldless
   response. Keep unimplemented IDs in private notes.
3. Update the matching count assertion in `D/registry/tests.rs` for
   `http.len()` (including OAuth) or `ws_ids.len()`.
4. For special HTTP limits update `published_limits` in `D/registry/limits.rs`,
   `D/registry/limits/tests.rs`, `C/src/runtime/http/transport/tests/limits.rs`
   and `C/README.md` as applicable.
5. Update both totals and the area table in `README.md`, including the order
   read/write split. Keep `CHANGELOG.md` entries under `[Unreleased]` brief,
   in Korean and relevant to users of published versions.

## Handle a missing ID

1. Check its previous detail URL and public notices. If unconfirmed, keep code,
   inventory and baseline unchanged and report the gap.
2. Even after confirmation, deleting a public API breaks callers. Keep the API
   and inventory row unless the requester explicitly asks for deletion. For an
   authorized deletion, reverse the implementation and registration steps.
3. Let the next reviewed full baseline omit the confirmed removal. Never splice
   old hashes back in. `D/registry/tests.rs` requires registry and inventory
   equality. No test requires baseline equality. Report retained IDs from
   `inventory_difference.removed` in the capture.

## Finish an update

Run the affected mock first. For `ka10081`, use
`cargo test -p kiwoom-client --locked --test charts mock_ka10081`.
Run the full checks from the workspace root.

```sh
cargo +nightly-2026-11-19 fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
if test -f scripts/check_api_inventory.py; then python3 -B scripts/check_api_inventory.py --fail-on-unimplemented; fi
if test -f scripts/check_architecture.py; then python3 -B scripts/check_architecture.py; fi
if test -d scripts/tests; then python3 -B -m unittest discover -s scripts/tests; fi
```

Loopback listeners are in `C/src/runtime/http/transport/tests/{server,authentication}.rs`
(`Server::start` also serves `mod.rs` and `limits.rs`) and
`C/src/runtime/ws/transport/tests.rs`. If the sandbox denies sockets, still run
the affected `C/tests` mocks and `cargo test -p kiwoom-domain --locked registry::tests`.
Report each blocked test name and OS error. Do not count blocked tests as passed.

When all candidates are resolved, checks pass and coverage is complete, follow
[source tracking](source-tracking.md#using-and-updating-the-baseline) to replace
`api-guide-baseline.json` from the reviewed public capture. Re-run `diff` against that
snapshot with a fresh output path and expect exit 0. Report any gaps or failed
checks as unfinished. Mock tests establish no live behavior.
