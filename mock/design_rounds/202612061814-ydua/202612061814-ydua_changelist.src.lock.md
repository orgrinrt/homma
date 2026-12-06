# src changelist

Implements the doc changelist of round 202612061814-ydua.

CHANGE mock/crates/homma-api/src/config/tables.rs: `SummaryConfig` FROM `enabled`, `command` and `model` TO those and `api_key_env`, `api_url` and `api_model` with the defaults the design gives, the table still refusing an unknown key; its tests filed
CHANGE mock/crates/homma-core/src/lib.rs: the `model` module declared
CHANGE mock/crates/homma-core/src/model.rs: the call of the model API FROM none TO `ModelApi`, `ModelApiError` with `CreditsOut`, `Unreachable` and `Fault`, the classification of a status and a body by the table, and `scrub`, which takes a key's text out of a reason
CHANGE mock/crates/homma-core/src/model_tests.rs: the wire tests against a stand-in server: the request sent, each status of the table, an unreachable host, the key's made-up value in no error
CHANGE mock/crates/homma-engine/src/cmd/summary/api.rs: the API-first call FROM none TO `ApiFirst`, implementing `OneShot` over an `Api` and the run of the product, with `Key` whose debug form hides it, the one line on a fall back and the size over which the API is not asked
CHANGE mock/crates/homma-engine/src/cmd/summary/api_tests.rs: the key absent, the credits out, a fault, the API answering with the product not run, an empty answer from each path, the one line once, the size over which no call goes to the API, the key's made-up value in no output, error, note or cache file
CHANGE mock/crates/homma-engine/src/cmd/summary/mod.rs: `api` declared; `pass` making its call through the API first
CHANGE mock/crates/homma-engine/src/cmd/ask/mod.rs: `run` making its call through the API first
CHANGE mock/crates/homma-engine/src/cmd/ask/cache.rs: an answer or a partial empty once trimmed refused, not written
CHANGE mock/crates/homma-engine/src/cmd/ask/cache_tests.rs: the refusal of an empty answer and an empty partial, and the non-empty control

## Open topics this round was filed

- `a-small-model-call-goes-through-the-api-first`: this round's own; every decision is in the changes above.
